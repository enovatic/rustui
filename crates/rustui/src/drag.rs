//! Glisser-déposer et listes triables : d'après `@dnd-kit/core` et `@dnd-kit/sortable` (MIT).
//!
//! Une [`DragArea`] réunit les éléments déplaçables d'un composant ; une [`SortList`] y range ceux d'une même liste.
//! Souris, doigt et clavier passent par la même session : elle mesure les éléments au départ, puis cherche à chaque
//! mouvement celui que l'élément tenu recouvre.

use crate::behavior::auto_id;
use crate::overlay::dom::{
    Frame, Listener, Slot, Timer, active_element, body, cleanup, focus, listen, listen_touch, microtask, num,
    observe_size, prop, set_style, style_of, target_of,
};
use leptos::leptos_dom::helpers::IntervalHandle;
use leptos::mount::mount_to;
use leptos::prelude::*;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::{
    self, Element, Event, HtmlElement, KeyboardEvent, MouseEvent, ScrollBehavior, ScrollToOptions, TouchEvent,
};
use send_wrapper::SendWrapper;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

// ------------------------------------------------------------------ géométrie

/// Déplacement, en pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DragShift {
    pub x: f64,
    pub y: f64,
}

impl DragShift {
    const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    fn plus(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
    }

    fn minus(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y)
    }

    fn distance(self, other: Self) -> f64 {
        (self.x - other.x).hypot(self.y - other.y)
    }

    fn css(self) -> String {
        // `0.0 +` : un zéro négatif s'écrirait « -0 ».
        format!("translate3d({}px, {}px, 0)", num(0.0 + js_round(self.x)), num(0.0 + js_round(self.y)))
    }
}

/// Arrondi de JavaScript : les moitiés vont vers le haut, y compris sous zéro.
fn js_round(value: f64) -> f64 {
    (value + 0.5).floor()
}

/// Rectangle dans la partie visible de la page.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DragRect {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

impl DragRect {
    pub(crate) fn of(el: &Element) -> Self {
        let rect = el.get_bounding_client_rect();
        Self { left: rect.left(), top: rect.top(), width: rect.width(), height: rect.height() }
    }

    pub fn right(&self) -> f64 {
        self.left + self.width
    }

    pub fn bottom(&self) -> f64 {
        self.top + self.height
    }

    fn moved(self, by: DragShift) -> Self {
        Self { left: self.left + by.x, top: self.top + by.y, ..self }
    }

    fn center(&self) -> DragShift {
        DragShift::new(self.left + self.width * 0.5, self.top + self.height * 0.5)
    }

    fn corners(&self) -> [DragShift; 4] {
        [
            DragShift::new(self.left, self.top),
            DragShift::new(self.right(), self.top),
            DragShift::new(self.left, self.bottom()),
            DragShift::new(self.right(), self.bottom()),
        ]
    }
}

/// Place d'un élément sans la transformation qu'il porte.
fn resting_rect(el: &Element) -> DragRect {
    let rect = DragRect::of(el);
    let style = style_of(el);
    let Some((DragShift { x, y }, (scale_x, scale_y))) = transform_of(&style) else { return rect };
    let origin = style.get_property_value("transform-origin").unwrap_or_default();
    let mut origin = origin.split(' ').map(|part| part.trim_end_matches("px").parse().unwrap_or(0.0));
    let (origin_x, origin_y): (f64, f64) = (origin.next().unwrap_or(0.0), origin.next().unwrap_or(0.0));
    DragRect {
        left: rect.left - x - (1.0 - scale_x) * origin_x,
        top: rect.top - y - (1.0 - scale_y) * origin_y,
        width: if scale_x == 0.0 { rect.width } else { rect.width / scale_x },
        height: if scale_y == 0.0 { rect.height } else { rect.height / scale_y },
    }
}

/// Déplacement et agrandissement appliqués à un élément.
fn transform_of(style: &web_sys::CssStyleDeclaration) -> Option<(DragShift, (f64, f64))> {
    let transform = style.get_property_value("transform").unwrap_or_default();
    let numbers = |from: usize| -> Vec<f64> {
        transform[from..transform.len() - 1].split(", ").map(|part| part.parse().unwrap_or_default()).collect()
    };
    if transform.starts_with("matrix3d(") {
        let cells = numbers(9);
        Some((DragShift::new(cells[12], cells[13]), (cells[0], cells[5])))
    } else if transform.starts_with("matrix(") {
        let cells = numbers(7);
        Some((DragShift::new(cells[4], cells[5]), (cells[0], cells[3])))
    } else {
        None
    }
}

/// Amène au centre de l'écran un élément qui en est sorti.
fn bring_back(el: &Element) {
    let rect = resting_rect(el);
    let view = window();
    let size = |value: Result<JsValue, JsValue>| value.ok().and_then(|size| size.as_f64()).unwrap_or_default();
    let out = rect.bottom() <= 0.0
        || rect.right() <= 0.0
        || rect.top >= size(view.inner_height())
        || rect.left >= size(view.inner_width());
    if out {
        let options = web_sys::ScrollIntoViewOptions::new();
        options.set_block(web_sys::ScrollLogicalPosition::Center);
        options.set_inline(web_sys::ScrollLogicalPosition::Center);
        el.scroll_into_view_with_scroll_into_view_options(&options);
    }
}

/// Un contenu unique compte plus que la boîte qui le porte.
fn carried(overlay: &HtmlElement) -> HtmlElement {
    let only = overlay.first_element_child().filter(|_| overlay.child_element_count() == 1);
    only.and_then(|el| el.dyn_into::<HtmlElement>().ok()).unwrap_or_else(|| overlay.clone())
}

// ------------------------------------------------------------------ défilement

fn page_scroller() -> Option<Element> {
    document().scrolling_element()
}

/// Éléments défilants qui contiennent `el`, du plus proche à la page.
fn scrollers_of(el: &Element) -> Vec<Element> {
    let mut found = Vec::new();
    let page = page_scroller();
    let mut node = Some(el.clone());
    while let Some(current) = node {
        let style = style_of(&current);
        let css = |name: &str| style.get_property_value(name).unwrap_or_default();
        let scrolls = |name: &str| ["auto", "scroll", "overlay"].iter().any(|value| css(name).contains(value));
        if &current != el && ["overflow", "overflow-x", "overflow-y"].into_iter().any(scrolls) {
            found.push(current.clone());
        }
        if css("position") == "fixed" {
            return found;
        }
        node = current.parent_element();
    }
    found.extend(page.filter(|page| !found.contains(page)));
    found
}

fn scroll_of(scrollers: &[Element]) -> DragShift {
    scrollers.iter().fold(DragShift::default(), |sum, el| {
        // `scrollLeft` a des décimales, que web-sys arrondit.
        let read = |name: &str| prop(el, name).as_f64().unwrap_or_default();
        sum.plus(DragShift::new(read("scrollLeft"), read("scrollTop")))
    })
}

/// Partie visible d'un élément défilant.
fn visible_rect(el: &Element) -> DragRect {
    if page_scroller().as_ref() == Some(el) {
        let size = |value: Result<JsValue, JsValue>| value.ok().and_then(|size| size.as_f64()).unwrap_or_default();
        return DragRect {
            left: 0.0,
            top: 0.0,
            width: size(window().inner_width()),
            height: size(window().inner_height()),
        };
    }
    DragRect::of(el)
}

/// Positions extrêmes du défilement, et si elles sont atteintes.
struct Ends {
    max: DragShift,
    top: bool,
    left: bool,
    bottom: bool,
    right: bool,
}

impl Ends {
    fn of(el: &Element) -> Self {
        let (width, height) = if page_scroller().as_ref() == Some(el) {
            let view = visible_rect(el);
            (view.width, view.height)
        } else {
            (f64::from(el.client_width()), f64::from(el.client_height()))
        };
        let max = DragShift::new(f64::from(el.scroll_width()) - width, f64::from(el.scroll_height()) - height);
        let at = scroll_of(std::slice::from_ref(el));
        Self { max, top: at.y <= 0.0, left: at.x <= 0.0, bottom: at.y >= max.y, right: at.x >= max.x }
    }
}

/// Vitesse du défilement quand le pointeur approche d'un bord, à chaque tour de minuterie.
fn edge_speed(el: &Element, at: DragShift) -> DragShift {
    const NEAR: f64 = 0.2;
    const FASTEST: f64 = 10.0;
    let view = visible_rect(el);
    let ends = Ends::of(el);
    let (near_x, near_y) = (view.width * NEAR, view.height * NEAR);
    let y = if !ends.top && at.y <= view.top + near_y {
        -FASTEST * ((view.top + near_y - at.y) / near_y).abs()
    } else if !ends.bottom && at.y >= view.bottom() - near_y {
        FASTEST * ((view.bottom() - near_y - at.y) / near_y).abs()
    } else {
        0.0
    };
    let x = if !ends.right && at.x >= view.right() - near_x {
        FASTEST * ((view.right() - near_x - at.x) / near_x).abs()
    } else if !ends.left && at.x <= view.left + near_x {
        -FASTEST * ((view.left + near_x - at.x) / near_x).abs()
    } else {
        0.0
    };
    DragShift::new(x, y)
}

fn smooth_scroll(el: &Element, left: Option<f64>, top: Option<f64>, by: bool) {
    let options = ScrollToOptions::new();
    options.set_behavior(ScrollBehavior::Smooth);
    if let Some(left) = left {
        options.set_left(left);
    }
    if let Some(top) = top {
        options.set_top(top);
    }
    if by {
        el.scroll_by_with_scroll_to_options(&options);
    } else {
        el.scroll_to_with_scroll_to_options(&options);
    }
}

// ------------------------------------------------------------------ réglages

/// Choix de l'élément visé par celui qu'on tient.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DragCollision {
    /// Celui dont le centre est le plus proche.
    #[default]
    ClosestCenter,
    /// Celui dont les coins sont les plus proches.
    ClosestCorners,
    /// Celui que l'élément tenu recouvre le plus.
    Overlap,
    /// Celui qui se trouve sous le pointeur. Rien n'est visé au clavier.
    UnderPointer,
}

impl DragCollision {
    /// Éléments visés, du plus proche au plus lointain.
    pub(crate) fn rank<'a>(
        self,
        held: DragRect,
        pointer: Option<DragShift>,
        places: &'a [(String, DragRect)],
    ) -> Vec<&'a str> {
        let corners = |rect: &DragRect, from: [DragShift; 4]| {
            let sum: f64 = rect.corners().iter().zip(from).map(|(corner, from)| corner.distance(from)).sum();
            (sum / 4.0 * 10_000.0).round() / 10_000.0
        };
        let score = |rect: &DragRect| match self {
            Self::ClosestCenter => Some(rect.center().distance(held.center())),
            Self::ClosestCorners => Some(corners(rect, held.corners())),
            Self::Overlap => {
                let width = held.right().min(rect.right()) - held.left.max(rect.left);
                let height = held.bottom().min(rect.bottom()) - held.top.max(rect.top);
                if width <= 0.0 || height <= 0.0 {
                    return None;
                }
                let shared = width * height;
                let ratio = shared / (held.width * held.height + rect.width * rect.height - shared);
                let ratio = (ratio * 10_000.0).round() / 10_000.0;
                (ratio > 0.0).then_some(-ratio)
            }
            Self::UnderPointer => {
                let at = pointer?;
                let inside = rect.top <= at.y && at.y <= rect.bottom() && rect.left <= at.x && at.x <= rect.right();
                inside.then(|| corners(rect, [at; 4]))
            }
        };
        let mut ranked: Vec<_> = places.iter().filter_map(|(id, rect)| Some((id.as_str(), score(rect)?))).collect();
        ranked.sort_by(|a, b| a.1.total_cmp(&b.1));
        ranked.into_iter().map(|(id, _)| id).collect()
    }
}

/// Corrige le déplacement demandé, d'après la place de l'élément tenu au départ.
pub type DragModifier = Arc<dyn Fn(DragShift, DragRect) -> DragShift + Send + Sync>;

/// Ce que le pointeur vise : identifiant tenu, sa place, le pointeur et les places de tous les éléments.
pub(crate) type DragAim =
    Arc<dyn Fn(&str, DragRect, Option<DragShift>, &[(String, DragRect)]) -> Option<String> + Send + Sync>;

/// Ce qui est tenu, ce qui est visé et le chemin parcouru, défilement compris.
#[derive(Clone, Debug, PartialEq)]
pub struct DragEvent {
    pub active: String,
    pub over: Option<String>,
    pub delta: DragShift,
}

/// Annonces destinées aux lecteurs d'écran, en anglais par défaut.
#[derive(Clone, Copy)]
pub struct DragTexts {
    /// Mode d'emploi lu avec chaque poignée.
    pub instructions: &'static str,
    pub picked_up: fn(active: &str) -> String,
    pub moved: fn(active: &str, over: Option<&str>) -> String,
    pub dropped: fn(active: &str, over: Option<&str>) -> String,
    pub cancelled: fn(active: &str) -> String,
}

impl Default for DragTexts {
    fn default() -> Self {
        Self {
            instructions: "\n    To pick up a draggable item, press the space bar.\n    While dragging, use the arrow keys to move the item.\n    Press space again to drop the item in its new position, or press escape to cancel.\n  ",
            picked_up: |active| format!("Picked up draggable item {active}."),
            moved: |active, over| match over {
                Some(over) => format!("Draggable item {active} was moved over droppable area {over}."),
                None => format!("Draggable item {active} is no longer over a droppable area."),
            },
            dropped: |active, over| match over {
                Some(over) => format!("Draggable item {active} was dropped over droppable area {over}"),
                None => format!("Draggable item {active} was dropped."),
            },
            cancelled: |active| format!("Dragging was cancelled. Draggable item {active} was dropped."),
        }
    }
}

/// Attente avant que le doigt prenne un élément : le temps à tenir, et l'écart en pixels qui l'annule.
#[derive(Clone, Copy)]
pub(crate) struct TouchHold {
    pub delay: Duration,
    pub tolerance: f64,
}

/// Réglages et réactions d'une zone.
#[derive(Clone, Default)]
pub(crate) struct DragSetup {
    pub collision: DragCollision,
    pub modifiers: Vec<DragModifier>,
    /// Chemin que la souris doit dépasser avant de prendre l'élément, pour laisser passer les clics.
    pub mouse_distance: f64,
    /// Sans valeur, le doigt prend l'élément aussitôt.
    pub touch_hold: Option<TouchHold>,
    pub texts: DragTexts,
    pub on_start: Option<Callback<String>>,
    /// Choisit ce qui est visé, à la place de `collision`.
    pub aim: Option<DragAim>,
    pub on_move: Option<Callback<DragEvent>>,
    pub on_over: Option<Callback<DragEvent>>,
    pub on_end: Option<Callback<DragEvent>>,
    pub on_cancel: Option<Callback<DragEvent>>,
}

/// Déplace l'élément `from` à la place `to`.
///
/// ```
/// # use rustui::array_move;
/// assert_eq!(array_move(&["a", "b", "c", "d"], 0, 2), ["b", "c", "a", "d"]);
/// ```
pub fn array_move<T: Clone>(items: &[T], from: usize, to: usize) -> Vec<T> {
    let mut items = items.to_vec();
    if from < items.len() {
        let item = items.remove(from);
        items.insert(to.min(items.len()), item);
    }
    items
}

// ------------------------------------------------------------------ session

/// Place mesurée au départ, qui suit ensuite le défilement.
struct Place {
    rect: DragRect,
    scrollers: Rc<Vec<Element>>,
    scroll: DragShift,
}

impl Place {
    fn now(&self) -> DragRect {
        self.rect.moved(self.scroll.minus(scroll_of(&self.scrollers)))
    }
}

struct Session {
    /// Position du pointeur au départ, absente au clavier.
    pointer: Option<DragShift>,
    translate: DragShift,
    rect: DragRect,
    /// Copie flottante, si le composant en montre une : c'est elle qui compte alors.
    overlay: Option<DragRect>,
    places: Vec<(String, Place)>,
    /// Éléments défilants autour de l'élément visé, et le parent qui les a donnés.
    scrollers: Vec<Element>,
    parent: Option<Element>,
    scroll: DragShift,
    /// Directions déjà prises par le pointeur : un bord ne fait défiler que s'il a été approché.
    toward: [bool; 4],
    edge: Option<(Element, DragShift)>,
    ticks: Option<IntervalHandle>,
    reference: Option<DragShift>,
    delta: DragShift,
    listeners: Vec<Listener>,
    scroll_listeners: Vec<Listener>,
    /// Écouteurs gardés un instant après la fin : ils arrêtent le clic qui suit le relâchement.
    lasting: Vec<Listener>,
}

impl Drop for Session {
    fn drop(&mut self) {
        if let Some(ticks) = self.ticks.take() {
            ticks.clear();
        }
    }
}

impl Session {
    fn held(&self) -> DragRect {
        self.overlay.unwrap_or(self.rect)
    }

    fn places_now(&self) -> Vec<(String, DragRect)> {
        self.places.iter().map(|(id, place)| (id.clone(), place.now())).collect()
    }
}

#[derive(Clone)]
struct Node {
    id: String,
    slot: Slot,
    items: Signal<Vec<String>>,
    list: Option<SortKey>,
}

type SortKey = StoredValue<()>;

/// Repère la poignée d'un élément déplaçable.
const GRIP: &str = "[aria-roledescription=sortable]";

fn point(of: &JsValue) -> DragShift {
    let read = |name: &str| prop(of, name).as_f64().unwrap_or_default();
    DragShift::new(read("clientX"), read("clientY"))
}

fn touch_point(ev: &TouchEvent) -> DragShift {
    let touch = ev.touches().item(0).or_else(|| ev.changed_touches().item(0));
    touch.map(|touch| point(&touch)).unwrap_or_default()
}

// ------------------------------------------------------------------ zone

/// Zone dans laquelle des éléments se déplacent.
#[derive(Clone, Copy)]
pub(crate) struct DragArea {
    /// Élément tenu.
    pub active: RwSignal<Option<String>>,
    pub over: RwSignal<Option<String>>,
    keyboard: RwSignal<bool>,
    shift: RwSignal<DragShift>,
    origin: RwSignal<Option<DragRect>>,
    overlaid: RwSignal<bool>,
    rects: RwSignal<Arc<Vec<(String, DragRect)>>>,
    /// Dernier geste terminé : les éléments écartés reviennent à leur place s'il n'a rien changé.
    last: RwSignal<Option<(String, String)>>,
    news: RwSignal<String>,
    described_by: Signal<Option<String>>,
    nodes: StoredValue<Vec<Node>>,
    setup: StoredValue<DragSetup>,
    session: StoredValue<Option<SendWrapper<Rc<RefCell<Session>>>>>,
    /// Écouteurs d'un appui qui n'a pas encore pris l'élément.
    pending: StoredValue<Option<SendWrapper<Vec<Listener>>>>,
    hold: Timer,
    /// Copies flottantes montrées en ce moment.
    copies: StoredValue<Vec<Owner>>,
    /// Ce qui a le focus dans la liste, ou vient de le perdre.
    focused: StoredValue<Option<SendWrapper<HtmlElement>>>,
    /// Élément qui avait le focus quand le clavier a pris l'objet.
    gripped: StoredValue<Option<SendWrapper<Element>>>,
}

/// Apparence de la copie flottante.
#[derive(Clone, Copy, Default)]
pub(crate) struct OverlayLook {
    pub class: MaybeProp<String>,
    /// Opacité de l'original pendant que la copie rejoint sa place. Sans valeur, la copie disparaît aussitôt.
    pub landing: Option<&'static str>,
}

/// Change la liste. Déplacer un élément dans le document lui fait perdre le focus : il le reprend ensuite,
/// ou `relay` désigne celui qui le reçoit si l'élément a disparu.
fn keep_focus(change: impl FnOnce(), relay: impl FnOnce() -> Option<Element> + 'static) {
    let focused = active_element().filter(|el| *el != body()).map(SendWrapper::new);
    change();
    let Some(focused) = focused else { return };
    let restore = move || {
        if active_element().is_some_and(|el| el != body()) {
            return;
        }
        if focused.is_connected() {
            focus(&focused, true);
        } else if let Some(relay) = relay() {
            focus(relay.unchecked_ref(), true);
        }
    };
    set_timeout(restore, Duration::ZERO);
}

impl DragArea {
    pub fn new(setup: DragSetup) -> Self {
        let area = Self {
            active: RwSignal::new(None),
            over: RwSignal::new(None),
            keyboard: RwSignal::new(false),
            shift: RwSignal::new(DragShift::default()),
            origin: RwSignal::new(None),
            overlaid: RwSignal::new(false),
            rects: RwSignal::new(Arc::default()),
            last: RwSignal::new(None),
            news: RwSignal::new(String::new()),
            described_by: auto_id(MaybeProp::default()),
            nodes: StoredValue::new(Vec::new()),
            setup: StoredValue::new(setup),
            session: StoredValue::new(None),
            pending: StoredValue::new(None),
            hold: Timer::new(),
            copies: StoredValue::new(Vec::new()),
            focused: StoredValue::new(None),
            gripped: StoredValue::new(None),
        };
        on_cleanup(move || {
            drop(area.session.try_update_value(Option::take));
            drop(area.pending.try_update_value(Option::take));
        });
        // Safari ne laisse bloquer le défilement que si un écouteur non passif existait avant le geste.
        Effect::new(move |_| {
            let window = window();
            crate::overlay::dom::hold(crate::overlay::dom::listen_scroll::<TouchEvent>(
                &window,
                "touchmove",
                false,
                |_| {},
            ));
            area.follow_focus();
        });
        area
    }

    fn follow_focus(self) {
        use crate::overlay::dom::hold;
        let inside = move |ev: &Event| {
            let el = ev.target()?.dyn_into::<HtmlElement>().ok()?;
            self.present().iter().any(|(_, own)| own.contains(Some(&el))).then(|| SendWrapper::new(el))
        };
        hold(listen::<Event>(&document(), "focusin", false, move |ev| self.focused.set_value(inside(&ev))));
        hold(listen::<Event>(&document(), "focusout", false, move |ev| {
            let left = inside(&ev);
            // Un élément déplacé dans la page perd aussi le focus : on lui laisse le temps de le reprendre.
            let forget = move || {
                if left.is_some() && active_element().is_none_or(|el| el == body()) {
                    self.focused.try_set_value(None);
                }
            };
            set_timeout(forget, Duration::from_millis(20));
        }));
    }

    /// Rend le focus à l'élément que le nouvel ordre vient de déplacer dans la page.
    fn refocus(self) {
        let restore = move || {
            if active_element().is_none_or(|el| el == body())
                && let Some(el) = self.focused.try_get_value().flatten().filter(|el| el.is_connected())
            {
                focus(&el, true);
            }
        };
        set_timeout(restore, Duration::ZERO);
    }

    fn session(self) -> Option<Rc<RefCell<Session>>> {
        self.session.try_with_value(|session| session.as_ref().map(|session| (**session).clone())).flatten()
    }

    /// Éléments présents : le dernier monté l'emporte quand plusieurs portent le même identifiant.
    fn present(self) -> Vec<(Node, HtmlElement)> {
        let mut found: Vec<(Node, HtmlElement)> = Vec::new();
        self.nodes.try_with_value(|nodes| {
            for node in nodes {
                let Some(el) = node.slot.peek().filter(|el| el.is_connected()) else { continue };
                match found.iter_mut().find(|(other, _)| other.id == node.id) {
                    Some(other) => *other = (node.clone(), el),
                    None => found.push((node.clone(), el)),
                }
            }
        });
        found
    }

    fn node(self, id: &str) -> Option<(Node, HtmlElement)> {
        self.present().into_iter().find(|(node, _)| node.id == id)
    }

    fn measure(self) -> Vec<(String, Place)> {
        // Les éléments d'une liste partagent leurs éléments défilants.
        let mut known: Option<(Option<Element>, Rc<Vec<Element>>)> = None;
        let place = |(node, el): (Node, HtmlElement)| {
            let parent = el.parent_element();
            let scrollers = match &known {
                Some((other, scrollers)) if *other == parent => scrollers.clone(),
                _ => Rc::new(scrollers_of(&el)),
            };
            known = Some((parent, scrollers.clone()));
            let scroll = scroll_of(&scrollers);
            (node.id, Place { rect: resting_rect(&el), scrollers, scroll })
        };
        self.present().into_iter().map(place).collect()
    }

    // -------------------------------------------------------------- début

    fn press_mouse(self, id: &str, ev: &MouseEvent) {
        const RIGHT: i16 = 2;
        if ev.button() == RIGHT || !self.can_start(ev) {
            return;
        }
        let from = point(ev);
        let distance = self.setup.with_value(|setup| setup.mouse_distance);
        if distance <= 0.0 {
            return self.hold_mouse(id, from);
        }
        let id = id.to_string();
        let moved = move |ev: MouseEvent| {
            if point(&ev).distance(from) > distance {
                self.give_up();
                self.hold_mouse(&id, from);
            }
        };
        let document = document();
        self.wait(vec![
            listen(&document, "mousemove", false, moved),
            listen::<MouseEvent>(&document, "mouseup", false, move |_| self.give_up()),
        ]);
    }

    fn hold_mouse(self, id: &str, from: DragShift) {
        if !self.begin(id, Some(from)) {
            return;
        }
        let document = document();
        self.listen(listen::<MouseEvent>(&document, "mousemove", false, move |ev| self.pointer_to(&ev, point(&ev))));
        self.listen(listen::<MouseEvent>(&document, "mouseup", false, move |_| self.finish(false)));
        self.watch_pointer();
    }

    fn press_touch(self, id: &str, ev: &TouchEvent) {
        if ev.touches().length() > 1 || !self.can_start(ev) {
            return;
        }
        // Écouté sur la cible : le doigt continue d'y envoyer ses évènements même si elle quitte la page.
        let Some(target) = target_of(ev) else { return };
        let from = touch_point(ev);
        let Some(TouchHold { delay, tolerance }) = self.setup.with_value(|setup| setup.touch_hold) else {
            return self.hold_touch(id, from, &target);
        };
        let moved = move |ev: TouchEvent| {
            if touch_point(&ev).distance(from) > tolerance {
                self.give_up();
            }
        };
        self.wait(vec![
            listen_touch(&target, "touchmove", false, moved),
            listen::<TouchEvent>(&target, "touchend", false, move |_| self.give_up()),
            listen::<TouchEvent>(&target, "touchcancel", false, move |_| self.give_up()),
        ]);
        let id = id.to_string();
        self.hold.start(delay.as_millis() as f64, move || {
            self.give_up();
            self.hold_touch(&id, from, &target);
        });
    }

    fn hold_touch(self, id: &str, from: DragShift, target: &Element) {
        if !self.begin(id, Some(from)) {
            return;
        }
        self.listen(listen_touch(target, "touchmove", false, move |ev| self.pointer_to(&ev, touch_point(&ev))));
        self.listen(listen::<TouchEvent>(target, "touchend", false, move |_| self.finish(false)));
        self.listen(listen::<TouchEvent>(target, "touchcancel", false, move |_| self.finish(true)));
        self.watch_pointer();
    }

    fn press_key(self, id: &str, ev: &KeyboardEvent) {
        if !matches!(ev.code().as_str(), "Space" | "Enter") || !self.can_start(ev) {
            return;
        }
        ev.prevent_default();
        if let Some((_, el)) = self.node(id) {
            bring_back(&el);
        }
        if !self.begin(id, None) {
            return;
        }
        self.gripped.set_value(target_of(ev).map(SendWrapper::new));
        self.watch_window();
        // Au tour suivant : la touche qui vient de prendre l'élément ne doit pas aussi le poser.
        let started = self.session();
        let keys = move || {
            let same = matches!((&started, self.session()), (Some(a), Some(b)) if Rc::ptr_eq(a, &b));
            if same {
                self.listen(listen::<KeyboardEvent>(&document(), "keydown", false, move |ev| self.key(&ev)));
            }
        };
        set_timeout(keys, Duration::ZERO);
    }

    fn can_start(self, ev: &Event) -> bool {
        self.session().is_none() && self.pending.with_value(Option::is_none) && !ev.default_prevented()
    }

    /// Garde un appui en attente : il prendra l'élément, ou sera abandonné.
    fn wait(self, mut listeners: Vec<Listener>) {
        let window = window();
        let escape = move |ev: KeyboardEvent| {
            if ev.code() == "Escape" {
                self.give_up();
            }
        };
        listeners.push(listen(&document(), "keydown", false, escape));
        for name in ["resize", "visibilitychange"] {
            listeners.push(listen::<Event>(&window, name, false, move |_| self.give_up()));
        }
        for name in ["dragstart", "contextmenu"] {
            listeners.push(listen::<Event>(&window, name, false, |ev| ev.prevent_default()));
        }
        self.pending.set_value(Some(SendWrapper::new(listeners)));
    }

    fn give_up(self) {
        self.hold.clear();
        if let Some(listeners) = self.pending.try_update_value(Option::take).flatten() {
            // Retirés au prochain tour : l'un d'eux est celui qui s'exécute.
            microtask(move || drop(listeners));
        }
    }

    fn listen(self, listener: Listener) {
        if let Some(session) = self.session() {
            session.borrow_mut().listeners.push(listener);
        }
    }

    fn watch_window(self) {
        let window = window();
        self.listen(listen::<Event>(&window, "resize", false, move |_| self.finish(true)));
        self.listen(listen::<Event>(&window, "visibilitychange", false, move |_| self.finish(true)));
    }

    fn watch_pointer(self) {
        self.watch_window();
        let window = window();
        for name in ["dragstart", "contextmenu"] {
            self.listen(listen::<Event>(&window, name, false, |ev| ev.prevent_default()));
        }
        let unselect = || {
            if let Ok(Some(selection)) = document().get_selection() {
                let _ = selection.remove_all_ranges();
            }
        };
        unselect();
        let document = document();
        let escape = move |ev: KeyboardEvent| {
            if ev.code() == "Escape" {
                self.finish(true);
            }
        };
        let lasting = [
            listen::<KeyboardEvent>(&document, "keydown", false, escape),
            listen::<Event>(&document, "click", true, |ev| ev.stop_propagation()),
            listen::<Event>(&document, "selectionchange", false, move |_| unselect()),
        ];
        if let Some(session) = self.session() {
            session.borrow_mut().lasting.extend(lasting);
        }
    }

    fn begin(self, id: &str, pointer: Option<DragShift>) -> bool {
        let Some((_, el)) = self.node(id) else { return false };
        let setup = self.setup.get_value();
        if let Some(on_start) = setup.on_start {
            on_start.run(id.to_string());
        }
        let rect = resting_rect(&el);
        let places = self.measure();
        let scrollers = scrollers_of(&el);
        let scroll = scroll_of(&scrollers);
        let rects: Vec<_> = places.iter().map(|(id, place)| (id.clone(), place.rect)).collect();
        let session = Session {
            pointer,
            translate: DragShift::default(),
            rect,
            overlay: None,
            places,
            scrollers: Vec::new(),
            parent: el.parent_element(),
            scroll,
            toward: [false; 4],
            edge: None,
            ticks: None,
            reference: None,
            delta: DragShift::default(),
            listeners: Vec::new(),
            scroll_listeners: Vec::new(),
            lasting: Vec::new(),
        };
        self.session.set_value(Some(SendWrapper::new(Rc::new(RefCell::new(session)))));
        self.follow_scroll(scrollers);
        self.rects.set(Arc::new(rects));
        self.keyboard.set(pointer.is_none());
        self.overlaid.set(false);
        self.shift.set(DragShift::default());
        self.origin.set(Some(rect));
        self.last.set(None);
        self.news.set((setup.texts.picked_up)(id));
        self.active.set(Some(id.to_string()));
        self.update();
        true
    }

    fn follow_scroll(self, scrollers: Vec<Element>) {
        let Some(session) = self.session() else { return };
        let page = page_scroller();
        let follow = |el: &Element| {
            let target: leptos::web_sys::EventTarget =
                if page.as_ref() == Some(el) { window().into() } else { el.clone().into() };
            listen::<Event>(&target, "scroll", false, move |_| self.update())
        };
        let listeners = scrollers.iter().map(follow).collect();
        let mut session = session.borrow_mut();
        session.scrollers = scrollers;
        let old = std::mem::replace(&mut session.scroll_listeners, listeners);
        microtask(move || drop(old));
    }

    // -------------------------------------------------------------- mouvement

    fn pointer_to(self, ev: &Event, at: DragShift) {
        if ev.cancelable() {
            ev.prevent_default();
        }
        if let Some(session) = self.session() {
            let mut session = session.borrow_mut();
            let translate = at.minus(session.pointer.unwrap_or_default());
            let step = translate.minus(session.translate);
            for (seen, way) in session.toward.iter_mut().zip([step.x < 0.0, step.x > 0.0, step.y < 0.0, step.y > 0.0]) {
                *seen |= way;
            }
            session.translate = translate;
        }
        self.update();
        self.scroll_edges();
    }

    /// Recalcule la place de l'élément tenu et ce qu'il vise.
    fn update(self) {
        let Some(session) = self.session() else { return };
        let Some(active) = self.active.get_untracked() else { return };
        let setup = self.setup.get_value();
        let (shift, delta, over, moved, overlaid) = {
            let mut session = session.borrow_mut();
            let held = session.held();
            let shift = setup.modifiers.iter().fold(session.translate, |shift, modify| modify(shift, held));
            let scrolled = scroll_of(&session.scrollers).minus(session.scroll);
            let delta = shift.plus(scrolled);
            let pointer = session.pointer.map(|from| from.plus(session.translate));
            let places = session.places_now();
            let held = held.moved(shift);
            let over = match &setup.aim {
                Some(aim) => aim(&active, held, pointer, &places).filter(|id| places.iter().any(|(own, _)| own == id)),
                None => setup.collision.rank(held, pointer, &places).first().map(ToString::to_string),
            };
            let moved = session.delta != delta;
            session.delta = delta;
            (shift, delta, over, moved, session.overlay.is_some())
        };
        // La copie flottante est fixe ; un élément resté dans la page suit son défilement.
        let applied = if overlaid { shift } else { delta };
        if self.shift.get_untracked() != applied {
            self.shift.set(applied);
        }
        let before = self.over.get_untracked();
        let event = |over: Option<String>| DragEvent { active: active.clone(), over, delta };
        if let Some(on_move) = setup.on_move.filter(|_| moved) {
            on_move.run(event(before.clone()));
        }
        if before == over {
            return;
        }
        self.over.set(over.clone());
        self.news.set((setup.texts.moved)(&active, over.as_deref()));
        if let Some((_, el)) = over.as_deref().and_then(|over| self.node(over)) {
            let parent = el.parent_element();
            if session.borrow().parent != parent {
                session.borrow_mut().parent = parent;
                self.follow_scroll(scrollers_of(&el));
            }
        }
        if let Some(on_over) = setup.on_over {
            keep_focus(|| on_over.run(event(over)), || None);
        }
    }

    /// Fait défiler tant que le pointeur reste près d'un bord.
    fn scroll_edges(self) {
        let Some(session) = self.session() else { return };
        let mut session = session.borrow_mut();
        let Some(from) = session.pointer else { return };
        let at = from.plus(session.translate);
        let [left, right, up, down] = session.toward;
        let edge = session.scrollers.iter().rev().find_map(|el| {
            let mut speed = edge_speed(el, at);
            if (speed.x < 0.0 && !left) || (speed.x > 0.0 && !right) {
                speed.x = 0.0;
            }
            if (speed.y < 0.0 && !up) || (speed.y > 0.0 && !down) {
                speed.y = 0.0;
            }
            (speed != DragShift::default()).then(|| (el.clone(), speed))
        });
        session.edge = edge;
        if session.edge.is_none() {
            if let Some(ticks) = session.ticks.take() {
                ticks.clear();
            }
        } else if session.ticks.is_none() {
            let tick = move || {
                let edge = self.session().and_then(|session| session.borrow().edge.clone());
                if let Some((el, speed)) = edge {
                    el.scroll_by_with_x_and_y(speed.x, speed.y);
                }
            };
            session.ticks = set_interval_with_handle(tick, Duration::from_millis(5)).ok();
        }
    }

    // -------------------------------------------------------------- clavier

    fn key(self, ev: &KeyboardEvent) {
        let code = ev.code();
        match code.as_str() {
            "Space" | "Enter" | "Tab" => {
                ev.prevent_default();
                return self.finish(false);
            }
            "Escape" => {
                ev.prevent_default();
                return self.finish(true);
            }
            "ArrowDown" | "ArrowUp" | "ArrowLeft" | "ArrowRight" => ev.prevent_default(),
            _ => return,
        }
        let Some(session) = self.session() else { return };
        let setup = self.setup.get_value();
        let held = {
            let session = session.borrow();
            let held = session.held();
            held.moved(setup.modifiers.iter().fold(session.translate, |shift, modify| modify(shift, held)))
        };
        let now = DragShift::new(held.left, held.top);
        let reference = *session.borrow_mut().reference.get_or_insert(now);
        let Some(target) = self.next_place(&session.borrow(), held, &code) else { return };
        let step = target.minus(now);
        let mut extra = DragShift::default();
        let scrollers = session.borrow().scrollers.clone();
        for el in &scrollers {
            let ends = Ends::of(el);
            let view = {
                let rect = visible_rect(el);
                if page_scroller().as_ref() == Some(el) {
                    rect
                } else {
                    DragRect { width: f64::from(el.client_width()), height: f64::from(el.client_height()), ..rect }
                }
            };
            let outer = DragRect::of(el);
            let (right, bottom) = if page_scroller().as_ref() == Some(el) {
                (view.width, view.height)
            } else {
                (outer.right(), outer.bottom())
            };
            let (forward_x, forward_y) = (code == "ArrowRight", code == "ArrowDown");
            let low_x = if forward_x { view.left } else { view.left + view.width / 2.0 };
            let high_x = if forward_x { right - view.width / 2.0 } else { right };
            let low_y = if forward_y { view.top } else { view.top + view.height / 2.0 };
            let high_y = if forward_y { bottom - view.height / 2.0 } else { bottom };
            let clamped = DragShift::new(high_x.min(low_x.max(target.x)), high_y.min(low_y.max(target.y)));
            let can_x = (forward_x && !ends.right) || (code == "ArrowLeft" && !ends.left);
            let can_y = (forward_y && !ends.bottom) || (code == "ArrowUp" && !ends.top);
            let at = scroll_of(std::slice::from_ref(el));
            if can_x && clamped.x != target.x {
                let goal = at.x + step.x;
                let reachable = (forward_x && goal <= ends.max.x) || (code == "ArrowLeft" && goal >= 0.0);
                if reachable && step.y == 0.0 {
                    // Le défilement suffit à amener l'élément voisin sous celui qu'on tient.
                    return smooth_scroll(el, Some(goal), None, false);
                }
                extra.x = if reachable {
                    at.x - goal
                } else if forward_x {
                    at.x - ends.max.x
                } else {
                    at.x
                };
                if extra.x != 0.0 {
                    smooth_scroll(el, Some(-extra.x), None, true);
                }
                break;
            } else if can_y && clamped.y != target.y {
                let goal = at.y + step.y;
                let reachable = (forward_y && goal <= ends.max.y) || (code == "ArrowUp" && goal >= 0.0);
                if reachable && step.x == 0.0 {
                    return smooth_scroll(el, None, Some(goal), false);
                }
                extra.y = if reachable {
                    at.y - goal
                } else if forward_y {
                    at.y - ends.max.y
                } else {
                    at.y
                };
                if extra.y != 0.0 {
                    smooth_scroll(el, None, Some(-extra.y), true);
                }
                break;
            }
        }
        session.borrow_mut().translate = target.minus(reference).plus(extra);
        self.update();
    }

    /// Place voisine dans la direction de la flèche.
    fn next_place(self, session: &Session, held: DragRect, code: &str) -> Option<DragShift> {
        let ahead = |rect: &DragRect| match code {
            "ArrowDown" => held.top < rect.top,
            "ArrowUp" => held.top > rect.top,
            "ArrowLeft" => held.left > rect.left,
            _ => held.left < rect.left,
        };
        let places: Vec<_> = session.places_now().into_iter().filter(|(_, rect)| ahead(rect)).collect();
        let ranked = DragCollision::ClosestCorners.rank(held, None, &places);
        let over = self.over.get_untracked();
        let first = *ranked.first()?;
        let id = if over.as_deref() == Some(first) { ranked.get(1).copied().unwrap_or(first) } else { first };
        let rect = places.iter().find(|(place, _)| place == id)?.1;
        let (new, el) = self.node(id)?;
        let active = self.active.get_untracked()?;
        let (active, _) = self.node(&active)?;
        let index = |node: &Node| node.items.with_untracked(|items| items.iter().position(|item| *item == node.id));
        let same_list = active.list.is_some() && active.list == new.list;
        let same_scroll = {
            let near = scrollers_of(&el);
            near.iter().enumerate().all(|(at, el)| session.scrollers.get(at) == Some(el))
        };
        let at = DragShift::new(rect.left, rect.top);
        if !(same_list && same_scroll && index(&active) < index(&new)) {
            return Some(at);
        }
        let offset = DragShift::new(held.width - rect.width, held.height - rect.height);
        Some(if offset.x != 0.0 && offset.y != 0.0 { at } else { at.minus(offset) })
    }

    // -------------------------------------------------------------- fin

    fn finish(self, cancelled: bool) {
        let Some(session) = self.session.try_update_value(Option::take).flatten() else { return };
        let (delta, lasting) = {
            let mut session = session.borrow_mut();
            if let Some(ticks) = session.ticks.take() {
                ticks.clear();
            }
            (session.delta, SendWrapper::new(std::mem::take(&mut session.lasting)))
        };
        // Retirés au prochain tour : l'un des écouteurs est celui qui s'exécute.
        microtask(move || drop(session));
        set_timeout(move || drop(lasting), Duration::from_millis(50));
        let Some(active) = self.active.get_untracked() else { return };
        let over = self.over.get_untracked();
        let setup = self.setup.get_value();
        self.news.set(if cancelled {
            (setup.texts.cancelled)(&active)
        } else {
            (setup.texts.dropped)(&active, over.as_deref())
        });
        // Une copie lâchée garde son apparence pendant qu'elle rejoint sa place, même si la liste change.
        for copy in self.copies.try_update_value(std::mem::take).into_iter().flatten() {
            copy.pause();
        }
        self.last.set(over.clone().map(|over| (active.clone(), over)));
        self.active.set(None);
        self.over.set(None);
        self.overlaid.set(false);
        self.shift.set(DragShift::default());
        self.origin.set(None);
        let (moved, held) = (active.clone(), active.clone());
        let handler = if cancelled { setup.on_cancel } else { setup.on_end };
        // Le contenu de l'élément a pu être reconstruit : sa nouvelle poignée prend le relais.
        let grip = move || self.node(&moved).and_then(|(_, el)| el.query_selector(GRIP).ok().flatten());
        keep_focus(
            move || {
                if let Some(handler) = handler {
                    handler.run(DragEvent { active, over, delta });
                }
            },
            grip,
        );
        if self.keyboard.get_untracked() {
            let held = held.clone();
            request_animation_frame(move || self.focus_dropped(&held));
        }
    }

    /// Après une pose au clavier, l'élément ou sa poignée prend le focus, même reconstruit dans une autre liste.
    fn focus_dropped(self, id: &str) {
        const FOCUSABLE: &str = "a,frame,iframe,input:not([type=hidden]):not(:disabled),select:not(:disabled),textarea:not(:disabled),button:not(:disabled),*[tabindex]";
        let active = active_element();
        if let Some(grip) = self.gripped.try_update_value(Option::take).flatten().filter(|grip| grip.is_connected()) {
            // La prise, si la page l'a gardée : le nouvel ordre ne lui a fait perdre le focus que le temps du déplacement.
            let lost = active.as_ref().is_none_or(|el| *el == body());
            if lost {
                focus((*grip).unchecked_ref(), true);
            }
            if lost || active.as_ref().is_some_and(|active| **active == *grip) {
                return;
            }
        }
        let Some((_, el)) = self.node(id) else { return };
        let is_grip = el.matches(GRIP).unwrap_or(false);
        let grip = if is_grip { None } else { el.query_selector(GRIP).ok().flatten() };
        let target = grip.unwrap_or_else(|| el.into());
        let first = if target.matches(FOCUSABLE).unwrap_or(false) {
            Some(target)
        } else {
            target.query_selector(FOCUSABLE).ok().flatten()
        };
        if let Some(first) = first.filter(|el| active.is_none_or(|active| **active != **el)) {
            focus(first.unchecked_ref(), false);
        }
    }

    // -------------------------------------------------------------- éléments

    fn register(self, node: Node) {
        let slot = node.slot;
        self.nodes.update_value(|nodes| nodes.push(node));
        on_cleanup(move || {
            self.nodes.try_update_value(|nodes| nodes.retain(|node| node.slot != slot));
        });
        // Un élément monté pendant le geste entre dans les mesures.
        Effect::new(move |_| {
            if slot.get().is_none() || self.active.with_untracked(Option::is_none) {
                return;
            }
            self.measure_again();
        });
    }

    /// Reprend les mesures pendant le geste, une fois la liste changée.
    fn measure_again(self) {
        let Some(session) = self.session() else { return };
        let places = self.measure();
        let rects = places.iter().map(|(id, place)| (id.clone(), place.rect)).collect();
        session.borrow_mut().places = places;
        self.rects.set(Arc::new(rects));
        self.update();
    }

    /// Mode d'emploi et annonces pour les lecteurs d'écran, à placer après le contenu de la zone.
    pub fn voice(self) -> impl IntoView {
        let mounted = RwSignal::new(false);
        Effect::new(move |_| mounted.set(true));
        let live = auto_id(MaybeProp::default());
        let instructions = self.setup.with_value(|setup| setup.texts.instructions);
        move || {
            mounted.get().then(|| {
                view! {
                    <div id=move || self.described_by.get() style="display:none">
                        {instructions}
                    </div>
                    <div
                        id=move || live.get()
                        style="position:fixed;top:0;left:0;width:1px;height:1px;margin:-1px;border:0;padding:0;overflow:hidden;clip:rect(0 0 0 0);clip-path:inset(100%);white-space:nowrap"
                        role="status"
                        aria-live="assertive"
                        aria-atomic="true"
                    >
                        {move || Some(self.news.get()).filter(|news| !news.is_empty())}
                    </div>
                }
            })
        }
    }

    /// Copie flottante de l'élément tenu, posée à la fin du document : elle suit le pointeur, l'original reste en place.
    pub fn overlay(self, look: OverlayLook, content: impl Fn(String) -> AnyView + Send + Sync + 'static) {
        let content = Arc::new(content);
        let home = Owner::current();
        Effect::new(move |_| {
            let (Some(active), Some(origin)) = (self.active.get(), self.origin.get()) else { return };
            let slot = Slot::new();
            let style = move || {
                let transition = if self.keyboard.get() { "transition:transform 250ms ease;" } else { "" };
                format!(
                    "position:fixed;touch-action:none;width:{}px;height:{}px;top:{}px;left:{}px;transform:{} scaleX(1) scaleY(1);{transition}z-index:999",
                    num(origin.width),
                    num(origin.height),
                    num(origin.top),
                    num(origin.left),
                    self.shift.get().css(),
                )
            };
            let content = Arc::clone(&content);
            let id = active.clone();
            let mount = move || {
                mount_to(body(), move || {
                    view! {
                        <div {..slot.capture()} class=move || look.class.get() style=style>
                            {untrack(|| content(id))}
                        </div>
                    }
                })
            };
            // Hors de cet effet : le contenu de la copie reste vivant jusqu'à ce qu'elle soit posée.
            let owner = home.as_ref().map_or_else(Owner::new, Owner::child);
            let mounted = owner.with(mount);
            self.copies.update_value(|copies| copies.push(owner));
            let node = slot.peek();
            let landing = look.landing.zip(node.clone());
            cleanup(move || {
                let Some((opacity, node)) = landing else { return drop(mounted) };
                // Avant le prochain affichage, une fois la liste remise en ordre.
                request_animation_frame(move || self.land(&active, &node, opacity, move || drop(mounted)));
            });
            let Some(node) = node else { return };
            let measured = carried(&node);
            let set = move |rect: DragRect| {
                if let Some(session) = self.session() {
                    let mut session = session.borrow_mut();
                    let place = session.overlay.unwrap_or(rect);
                    session.overlay = Some(DragRect { width: rect.width, height: rect.height, ..place });
                }
                self.overlaid.set(true);
                self.update();
            };
            set(DragRect::of(&measured));
            let target = measured.clone();
            observe_size(&measured, move || untrack(|| set(DragRect::of(&target))));
        });
    }

    /// Fait glisser la copie jusqu'à la place de l'élément posé, puis appelle `done`.
    fn land(self, id: &str, overlay: &HtmlElement, opacity: &str, done: impl FnOnce() + 'static) {
        let Some((_, el)) = self.node(id) else { return done() };
        let Some((from, _)) = transform_of(&style_of(overlay)) else { return done() };
        bring_back(&el);
        let (here, there) = (DragRect::of(&carried(overlay)), resting_rect(&el));
        let to = from.minus(DragShift::new(here.left - there.left, here.top - there.top));
        if from.css() == to.css() {
            return done();
        }
        // web-sys ne donne `animate` qu'avec ses API instables, qu'il faudrait activer dans chaque projet.
        let options = format!(
            r#"[[{{"transform":"{} scaleX(1) scaleY(1)"}},{{"transform":"{} scaleX(1) scaleY(1)"}}],{{"duration":250,"easing":"ease","fill":"forwards"}}]"#,
            from.css(),
            to.css(),
        );
        let options = js_sys::JSON::parse(&options).unwrap_or_default().unchecked_into::<js_sys::Array>();
        let Ok(animate) = prop(overlay, "animate").dyn_into::<js_sys::Function>() else { return done() };
        let Ok(animation) = animate.apply(overlay, &options) else { return done() };
        let before = HtmlElement::style(&el).get_property_value("opacity").unwrap_or_default();
        set_style(&el, "opacity", Some(opacity));
        let finished = Closure::once_into_js(move || {
            set_style(&el, "opacity", Some(&before).filter(|css| !css.is_empty()).map(String::as_str));
            done();
        });
        let _ = js_sys::Reflect::set(&animation, &"onfinish".into(), &finished);
    }
}

// ------------------------------------------------------------------ liste triable

/// Façon dont les éléments s'écartent pour celui qu'on tient.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SortStrategy {
    /// Aucun ne bouge.
    #[default]
    Hold,
    Horizontal,
    Vertical,
    /// Chacun prend la place et la taille de celui qu'il remplace, comme dans une grille.
    Grid,
    /// Seuls l'élément tenu et celui qu'il vise échangent leurs places.
    Swap,
}

/// Déplacement et agrandissement d'un élément.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Displacement {
    shift: DragShift,
    scale: (f64, f64),
}

impl Displacement {
    const fn by(x: f64, y: f64) -> Self {
        Self { shift: DragShift::new(x, y), scale: (1.0, 1.0) }
    }

    fn between(from: DragRect, to: DragRect) -> Self {
        Self {
            shift: DragShift::new(to.left - from.left, to.top - from.top),
            scale: (to.width / from.width, to.height / from.height),
        }
    }

    pub fn translate(self) -> String {
        self.shift.css()
    }

    pub fn css(self) -> String {
        format!("{} scaleX({}) scaleY({})", self.shift.css(), num(self.scale.0), num(self.scale.1))
    }
}

impl SortStrategy {
    fn displace(self, rects: &[Option<DragRect>], active: usize, over: usize, index: usize) -> Option<Displacement> {
        let rect = |at: usize| rects.get(at).copied().flatten();
        // L'axe de la liste : début et longueur de chaque élément.
        let along = |start: fn(&DragRect) -> f64, size: fn(&DragRect) -> f64| -> Option<f64> {
            let held = rect(active)?;
            let end = |rect: &DragRect| start(rect) + size(rect);
            if index == active {
                let target = rect(over)?;
                return Some(if active < over { end(&target) - end(&held) } else { start(&target) - start(&held) });
            }
            let before = index.checked_sub(1).and_then(rect);
            let gap = rect(index).map_or(0.0, |current| {
                let after = rect(index + 1);
                let lead = before.map(|before| start(&current) - end(&before));
                let trail = after.map(|after| start(&after) - end(&current));
                if active < index { lead.or(trail) } else { trail.or(lead) }.unwrap_or(0.0)
            });
            if index > active && index <= over {
                return Some(-size(&held) - gap);
            }
            if index < active && index >= over {
                return Some(size(&held) + gap);
            }
            Some(0.0)
        };
        match self {
            Self::Hold => None,
            Self::Horizontal => along(|r| r.left, |r| r.width).map(|x| Displacement::by(x, 0.0)),
            Self::Vertical => along(|r| r.top, |r| r.height).map(|y| Displacement::by(0.0, y)),
            Self::Grid => {
                let moved = array_move(rects, over, active);
                Some(Displacement::between(rect(index)?, moved.get(index).copied().flatten()?))
            }
            Self::Swap => {
                let other = if index == active {
                    over
                } else if index == over {
                    active
                } else {
                    return None;
                };
                Some(Displacement::between(rect(index)?, rect(other)?))
            }
        }
    }
}

const SLIDE: &str = "transform 200ms ease";

/// Liste dont les éléments changent de place entre eux.
#[derive(Clone, Copy)]
pub(crate) struct SortList {
    pub area: DragArea,
    key: SortKey,
    items: Signal<Vec<String>>,
    strategy: SortStrategy,
    /// Ordre au début du geste.
    before: StoredValue<Vec<String>>,
    active: Memo<Option<usize>>,
    over: Memo<Option<usize>>,
    rects: Memo<Vec<Option<DragRect>>>,
    /// Faux entre un changement d'ordre pendant le geste et les nouvelles mesures : personne ne s'écarte.
    measured: Memo<bool>,
}

impl SortList {
    pub fn new(area: DragArea, items: Signal<Vec<String>>, strategy: SortStrategy) -> Self {
        let place = move |id: RwSignal<Option<String>>| {
            Memo::new(move |_| {
                id.with(|id| id.as_ref().and_then(|id| items.with(|items| items.iter().position(|item| item == id))))
            })
        };
        let rects = Memo::new(move |_| {
            area.rects.with(|rects| {
                let find = |item: &String| rects.iter().find(|(id, _)| id == item).map(|(_, rect)| *rect);
                items.with(|items| items.iter().map(find).collect())
            })
        });
        let before = StoredValue::new(Vec::new());
        Effect::new(move |_| {
            if area.active.with(Option::is_some) {
                before.set_value(items.get_untracked());
            }
        });
        let order = RwSignal::new(items.get_untracked());
        Effect::new(move |_| {
            area.rects.track();
            order.set(items.get_untracked());
        });
        Effect::new(move |seen: Option<()>| {
            items.track();
            if seen.is_some() {
                area.refocus();
            }
            if seen.is_some() && area.active.with_untracked(Option::is_some) {
                // Une fois les éléments remis en ordre dans la page.
                microtask(move || area.measure_again());
            }
        });
        let measured = Memo::new(move |_| order.with(|order| items.with(|items| items == order)));
        let (active, over) = (place(area.active), place(area.over));
        Self { area, key: StoredValue::new(()), items, strategy, before, active, over, rects, measured }
    }

    /// Élément de la liste, à créer dans la portée réactive qui construit son contenu.
    pub fn item(self, id: String) -> SortItem {
        let slot = Slot::new();
        self.area.register(Node { id: id.clone(), slot, items: self.items, list: Some(self.key) });
        SortItem { list: self, id: StoredValue::new(id), slot }
    }
}

/// Place d'un élément une fois `from` posé en `to`.
fn moved_index(index: usize, from: usize, to: usize) -> usize {
    if index == from {
        to
    } else if from < index && index <= to {
        index - 1
    } else if to <= index && index < from {
        index + 1
    } else {
        index
    }
}

#[derive(Clone, Copy)]
pub(crate) struct SortItem {
    list: SortList,
    id: StoredValue<String>,
    /// Élément du document, à relier avec [`Slot::capture`].
    pub slot: Slot,
}

impl SortItem {
    fn is(self, id: RwSignal<Option<String>>) -> bool {
        self.id.with_value(|own| id.with(|id| id.as_ref() == Some(own)))
    }

    pub fn is_dragging(self) -> bool {
        self.is(self.list.area.active)
    }

    pub fn is_over(self) -> bool {
        self.is(self.list.area.over)
    }

    fn index(self) -> Option<usize> {
        self.id.with_value(|id| self.list.items.with(|items| items.iter().position(|item| item == id)))
    }

    /// Place de l'élément tenu puis de celui qui est visé, quand les deux sont dans la liste.
    pub fn travel(self) -> Option<(usize, usize)> {
        self.list.active.get().zip(self.list.over.get()).filter(|_| self.list.measured.get())
    }

    /// Vrai si l'élément tenu serait posé ici.
    pub fn is_target(self) -> bool {
        self.list.active.get().is_some() && self.index().is_some() && self.index() == self.list.over.get()
    }

    pub fn displacement(self) -> Option<Displacement> {
        let (active, over) = self.travel()?;
        let area = self.list.area;
        if self.is_dragging() && !area.overlaid.get() {
            return Some(Displacement { shift: area.shift.get(), scale: self.scale(over) });
        }
        let index = self.index()?;
        self.list.rects.with(|rects| self.list.strategy.displace(rects, active, over, index))
    }

    fn scale(self, over: usize) -> (f64, f64) {
        let target = self.list.rects.with(|rects| rects.get(over).copied().flatten());
        match (target, self.list.area.origin.get()) {
            (Some(over), Some(own)) => (over.width / own.width, over.height / own.height),
            _ => (1.0, 1.0),
        }
    }

    pub fn transition(self) -> Option<&'static str> {
        let area = self.list.area;
        if area.active.with(Option::is_some) {
            let held = self.is_dragging() && !area.overlaid.get() && !area.keyboard.get();
            return (!held).then_some(SLIDE);
        }
        let (active, over) = area.last.get()?;
        let back = self.list.items.with(|items| {
            if !self.list.before.with_value(|before| before == items) {
                return false;
            }
            let place = |id: &str| items.iter().position(|item| item == id);
            let (Some(active), Some(over), Some(own)) = (place(&active), place(&over), self.index()) else {
                return false;
            };
            array_move(items, active, over).get(own) != items.get(own)
        });
        back.then_some(SLIDE)
    }

    /// Écarte l'élément pendant le geste, puis l'anime vers sa place.
    pub fn follow(self) {
        Effect::new(move |_| {
            let Some(el) = self.slot.get() else { return };
            set_style(&el, "transition", self.transition());
            set_style(&el, "transform", self.displacement().map(|displacement| displacement.css()).as_deref());
        });
        self.glide();
    }

    /// Fait glisser l'élément vers sa nouvelle place quand un autre, ajouté ou retiré, la lui donne.
    fn glide(self) {
        let place = move || {
            let el = self.slot.peek().filter(|el| el.is_connected())?;
            let rect = resting_rect(&el);
            let scroll = scroll_of(&scrollers_of(&el));
            Some((el, rect.moved(scroll)))
        };
        let known = StoredValue::new(None::<DragRect>);
        let remember = move || {
            known.try_set_value(place().map(|(_, rect)| rect));
        };
        // Place prévue par le dernier geste : celui qui s'y trouve déjà n'a pas à glisser.
        let settled = StoredValue::new(None::<usize>);
        let before = StoredValue::new(None::<usize>);
        let frame = Frame::new();
        let rest = move |el: &HtmlElement| {
            let displacement = untrack(|| self.displacement()).map(|displacement| displacement.css());
            set_style(el, "transform", displacement.as_deref());
        };
        Effect::new(move |_| {
            if let Some(el) = self.slot.get() {
                observe_size(&el, remember);
            }
        });
        Effect::new(move |seen: Option<Vec<String>>| {
            let items = self.list.items.get();
            let travel = self.list.active.get().zip(self.list.over.get());
            let Some(index) = untrack(move || self.index()) else { return items };
            let last = before.get_value().replace(index);
            before.set_value(Some(index));
            let planned = settled.get_value();
            match travel {
                Some((from, to)) => settled.set_value(Some(moved_index(index, from, to))),
                None if last.is_none() => settled.set_value(Some(index)),
                None => {}
            }
            let Some(last) = last.filter(|_| seen.as_ref() != Some(&items)) else { return items };
            let glides = last != index && planned != Some(index);
            // Juste avant l'affichage, une fois la page à jour.
            frame.request(move || {
                let from = known.try_get_value().flatten();
                remember();
                let Some((el, to)) = place() else { return };
                // Un glissement à peine commencé a pu être interrompu.
                rest(&el);
                let Some(from) = from.filter(|_| glides) else { return };
                if from.left == to.left && from.top == to.top {
                    return;
                }
                set_style(&el, "transition", Some("transform 0ms linear"));
                set_style(&el, "transform", Some(&Displacement::between(to, from).css()));
                frame.request(move || {
                    if self.slot.peek().is_some() {
                        set_style(&el, "transition", Some(SLIDE));
                        rest(&el);
                    }
                });
            });
            items
        });
    }

    /// Attributs et écouteurs de la poignée.
    pub fn grip(self) -> impl leptos::attr::Attribute {
        let free = Signal::stored(false);
        (self.describe(free), self.handle(free))
    }

    /// Annonce l'élément, ou sa poignée, aux lecteurs d'écran.
    pub fn describe(self, disabled: Signal<bool>) -> impl leptos::attr::Attribute {
        let area = self.list.area;
        view! {
            <{..}
                role="button"
                tabindex="0"
                aria-disabled=move || if disabled.get() { "true" } else { "false" }
                aria-pressed=move || self.is_dragging().then_some("true")
                aria-roledescription="sortable"
                aria-describedby=move || area.described_by.get()
            />
        }
    }

    /// Ce qui prend l'élément : souris, doigt et clavier.
    pub fn handle(self, disabled: Signal<bool>) -> impl leptos::attr::Attribute {
        let area = self.list.area;
        let press = move |start: &dyn Fn(&str)| {
            if !disabled.get_untracked() {
                self.id.with_value(|id| start(id));
            }
        };
        view! {
            <{..}
                on:mousedown=move |ev: MouseEvent| press(&|id| area.press_mouse(id, &ev))
                on:touchstart=move |ev: TouchEvent| press(&|id| area.press_touch(id, &ev))
                on:keydown=move |ev: KeyboardEvent| press(&|id| area.press_key(id, &ev))
            />
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(lefts: &[f64]) -> Vec<Option<DragRect>> {
        lefts
            .windows(2)
            .map(|pair| Some(DragRect { left: pair[0], top: 0.0, width: pair[1] - pair[0], height: 10.0 }))
            .collect()
    }

    fn shifts(strategy: SortStrategy, rects: &[Option<DragRect>], active: usize, over: usize) -> Vec<f64> {
        (0..rects.len()).map(|at| strategy.displace(rects, active, over, at).map_or(0.0, |d| d.shift.x)).collect()
    }

    #[test]
    fn horizontal_list_opens_a_gap() {
        let rects = row(&[0.0, 100.0, 150.0, 230.0]);
        assert_eq!(shifts(SortStrategy::Horizontal, &rects, 0, 2), [130.0, -100.0, -100.0]);
        assert_eq!(shifts(SortStrategy::Horizontal, &rects, 2, 0), [80.0, 80.0, -150.0]);
        assert_eq!(shifts(SortStrategy::Horizontal, &rects, 1, 1), [0.0, 0.0, 0.0]);
        assert_eq!(SortStrategy::Hold.displace(&rects, 0, 2, 1), None);
    }

    #[test]
    fn swap_moves_two_items() {
        let rects = row(&[0.0, 100.0, 200.0, 300.0]);
        assert_eq!(shifts(SortStrategy::Swap, &rects, 0, 2), [200.0, 0.0, -200.0]);
        assert_eq!(shifts(SortStrategy::Grid, &rects, 0, 2), [200.0, -100.0, -100.0]);
    }

    #[test]
    fn moved_index_follows_array_move() {
        let items: Vec<usize> = (0..6).collect();
        for from in 0..6 {
            for to in 0..6 {
                let moved = array_move(&items, from, to);
                for index in 0..6 {
                    assert_eq!(moved[moved_index(index, from, to)], index);
                }
            }
        }
    }

    #[test]
    fn collisions_rank_the_nearest_first() {
        let places: Vec<_> = row(&[0.0, 100.0, 200.0, 300.0])
            .into_iter()
            .flatten()
            .zip(["a", "b", "c"])
            .map(|(rect, id)| (id.to_string(), rect))
            .collect();
        let held = DragRect { left: 130.0, top: 0.0, width: 100.0, height: 10.0 };
        assert_eq!(DragCollision::ClosestCenter.rank(held, None, &places), ["b", "c", "a"]);
        assert_eq!(DragCollision::Overlap.rank(held, None, &places), ["b", "c"]);
        assert_eq!(DragCollision::UnderPointer.rank(held, Some(DragShift::new(250.0, 5.0)), &places), ["c"]);
        assert!(DragCollision::UnderPointer.rank(held, None, &places).is_empty());
    }

    #[test]
    fn half_pixels_round_like_javascript() {
        assert_eq!(DragShift::new(-0.5, 2.5).css(), "translate3d(0px, 3px, 0)");
    }
}
