//! Déplacement des lignes du constructeur à la souris ou au doigt : une copie de la ligne suit le pointeur, un trait
//! montre où elle se posera, et Alt la duplique. D'après `filters-dnd.tsx` de ReUI (MIT).
//!
//! Pendant le geste, tout est peint directement dans la page : aucune ligne n'est recalculée avant le lâcher.

use super::context::FiltersHandle;
use crate::behavior::ElementSlot;
use crate::overlay::dom::{
    Frame, Listener, Timer, body, current_of, listen, listen_scroll, microtask, query_all, style_of,
};
use crate::overlay::dom::{css, rounded_for_screen, set_style};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, Event, HtmlElement, KeyboardEvent, MouseEvent, PointerEvent};
use send_wrapper::SendWrapper;

/// Une ligne, règle ou groupe : à la fois source et destination d'un déplacement.
pub(super) const ROW: &str = "[data-slot=\"filter-row\"]";
/// Destination « dans ce groupe » ; une ligne ne sait dire que « à côté ».
const ZONE: &str = "[data-drop-parent]";
const GROUP: &str = "[data-slot=\"filter-group\"]";

/// En deçà, un appui reste un clic.
const MOVE: f64 = 5.0;
/// Appui long au doigt, pour qu'un glissement fasse encore défiler la page.
const TOUCH_DELAY: f64 = 250.0;
const SCROLL_EDGE: f64 = 40.0;
const SCROLL_STEP: f64 = 12.0;
/// Moitié de l'écart entre deux lignes : visées, elles se touchent.
const SEAM: f64 = 6.0;
/// Durée pendant laquelle le clic qui suit un lâcher est ignoré.
const QUIET: f64 = 250.0;

// ------------------------------------------------------------------ calcul de la destination

/// Emplacement mesuré au début du geste.
#[derive(Clone, Debug, PartialEq)]
struct DropBox {
    top: f64,
    bottom: f64,
    left: f64,
    right: f64,
    /// Groupe où l'élément se posera.
    parent: String,
    /// Sa place dans ce groupe.
    index: usize,
    /// Nombre de lignes qui entourent celle-ci : la plus profonde l'emporte.
    depth: usize,
}

impl DropBox {
    fn contains(&self, x: f64, y: f64, grow: f64) -> bool {
        x >= self.left && x <= self.right && y >= self.top - grow && y <= self.bottom + grow
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Edge {
    Before,
    After,
}

/// Destination sous le pointeur.
#[derive(Clone, Debug, PartialEq)]
struct Landing {
    /// Rang de l'emplacement visé, parmi les zones sans `edge`, parmi les lignes avec.
    at: usize,
    edge: Option<Edge>,
    parent: String,
    index: usize,
}

fn deepest<'a>(boxes: impl Iterator<Item = &'a DropBox>, x: f64, y: f64, grow: f64) -> Option<(usize, &'a DropBox)> {
    let inside = boxes.enumerate().filter(|(_, place)| place.contains(x, y, grow));
    // À profondeur égale, la première rencontrée.
    inside.reduce(|best, other| if other.1.depth > best.1.depth { other } else { best })
}

/// Les zones passent avant les lignes, puis la plus profonde : le cadre d'un groupe entoure tout ce qu'il contient.
fn resolve<'a>(
    zones: impl Iterator<Item = &'a DropBox>,
    rows: impl Iterator<Item = &'a DropBox>,
    x: f64,
    y: f64,
) -> Option<Landing> {
    if let Some((at, zone)) = deepest(zones, x, y, 0.0) {
        return Some(Landing { at, edge: None, parent: zone.parent.clone(), index: zone.index });
    }
    let (at, row) = deepest(rows, x, y, SEAM)?;
    let after = y > row.top + (row.bottom - row.top) / 2.0;
    let edge = if after { Edge::After } else { Edge::Before };
    Some(Landing { at, edge: Some(edge), parent: row.parent.clone(), index: row.index + usize::from(after) })
}

/// L'élément resterait où il est. Une copie, elle, s'ajoute toujours.
fn stays(landing: &Landing, origin: Option<&(String, usize)>, copy: bool) -> bool {
    !copy
        && origin.is_some_and(|(parent, index)| {
            landing.parent == *parent && (landing.index == *index || landing.index == index + 1)
        })
}

// ------------------------------------------------------------------ mesures

struct Measured {
    place: DropBox,
    el: HtmlElement,
    /// Cadre du groupe d'une zone, éclairé avec elle.
    card: Option<HtmlElement>,
}

struct Surface {
    zones: Vec<Measured>,
    rows: Vec<Measured>,
    scroller: Option<HtmlElement>,
    /// Défilement au moment des mesures.
    scrolled: f64,
}

fn data<T: std::str::FromStr>(el: &HtmlElement, name: &str) -> Option<T> {
    el.get_attribute(name)?.parse().ok()
}

fn mark(el: &HtmlElement, name: &str, value: Option<&str>) {
    _ = match value {
        Some(value) => el.set_attribute(name, value),
        None => el.remove_attribute(name),
    };
}

/// L'élément le plus proche qui défile, celui-ci compris.
fn scroller_of(el: &HtmlElement) -> Option<HtmlElement> {
    let mut node = Some(el.clone());
    while let Some(el) = node {
        let overflow = css(&style_of(&el), "overflow-y");
        if matches!(overflow.as_str(), "auto" | "scroll" | "overlay") && el.scroll_height() > el.client_height() {
            return Some(el);
        }
        node = el.parent_element().and_then(|parent| parent.dyn_into().ok());
    }
    None
}

impl Surface {
    /// Ce que contient la ligne saisie est écarté : elle ne peut pas se poser dans elle-même.
    fn measure(root: &HtmlElement, dragged: &HtmlElement) -> Self {
        let depth = |el: &HtmlElement| {
            let mut depth = 0;
            let mut node = el.parent_element();
            while let Some(el) = node.filter(|el| !el.is_same_node(Some(root))) {
                depth += usize::from(el.matches(ROW).unwrap_or(false));
                node = el.parent_element();
            }
            depth
        };
        let measure = |el: HtmlElement, parent: &str, index: &str, card: Option<HtmlElement>| {
            let parent = el.get_attribute(parent)?;
            let rect = el.get_bounding_client_rect();
            let place = DropBox {
                top: rect.top(),
                bottom: rect.bottom(),
                left: rect.left(),
                right: rect.right(),
                parent,
                index: data(&el, index).unwrap_or(0),
                depth: depth(&el),
            };
            Some(Measured { place, el, card })
        };
        let inside = |el: &HtmlElement| dragged.contains(Some(el));
        let card = |el: &HtmlElement| el.closest(GROUP).ok().flatten().and_then(|card| card.dyn_into().ok());
        let zones = query_all(root, ZONE).into_iter().filter(|el| !inside(el)).filter_map(|el| {
            let card = card(&el);
            measure(el, "data-drop-parent", "data-drop-index", card)
        });
        let rows = query_all(root, ROW)
            .into_iter()
            .filter(|el| el.is_same_node(Some(dragged)) || !inside(el))
            .filter_map(|el| measure(el, "data-parent-id", "data-index", None));
        let scroller = scroller_of(root);
        Self {
            zones: zones.collect(),
            rows: rows.collect(),
            scrolled: scroller.as_ref().map_or(0.0, |el| f64::from(el.scroll_top())),
            scroller,
        }
    }

    fn resolve(&self, x: f64, y: f64) -> Option<Landing> {
        let scrolled = self.scroller.as_ref().map_or(self.scrolled, |el| f64::from(el.scroll_top()));
        let places = |list: &'_ [Measured]| list.iter().map(|measured| measured.place.clone()).collect::<Vec<_>>();
        let (zones, rows) = (places(&self.zones), places(&self.rows));
        resolve(zones.iter(), rows.iter(), x, y + scrolled - self.scrolled)
    }

    fn paint(&self, landing: Option<&Landing>) {
        for zone in &self.zones {
            mark(&zone.el, "data-drop-into", None);
            if let Some(card) = &zone.card {
                mark(card, "data-drop-into", None);
            }
        }
        for row in &self.rows {
            mark(&row.el, "data-drop-edge", None);
        }
        let Some(landing) = landing else { return };
        if let Some(edge) = landing.edge {
            let edge = if edge == Edge::After { "after" } else { "before" };
            return mark(&self.rows[landing.at].el, "data-drop-edge", Some(edge));
        }
        let zone = &self.zones[landing.at];
        mark(&zone.el, "data-drop-into", Some(""));
        if let Some(card) = &zone.card {
            mark(card, "data-drop-into", Some(""));
        }
    }
}

// ------------------------------------------------------------------ copie volante

/// La copie de la ligne, tenue par l'endroit où elle a été saisie.
struct Carry {
    el: HtmlElement,
    badge: HtmlElement,
    grab: (f64, f64),
}

fn element(tag: &str, class: &str) -> HtmlElement {
    let el: HtmlElement = document().create_element(tag).expect("balise connue").unchecked_into();
    el.set_class_name(class);
    el
}

/// La copie vit dans `<body>` : elle ne doit porter ni les identifiants de la ligne ni ses arrêts de tabulation.
fn strip(el: &Element) {
    for name in ["id", "data-node-id", "data-filter-cell", "data-dragging", "data-drop-noop", "data-drop-edge"] {
        _ = el.remove_attribute(name);
    }
    if el.get_attribute("data-slot").as_deref() == Some("filter-row") {
        _ = el.remove_attribute("data-slot");
    }
    _ = el.set_attribute("tabindex", "-1");
}

impl Carry {
    fn new(source: &HtmlElement, (x, y): (f64, f64)) -> Self {
        let rect = source.get_bounding_client_rect();
        let el = element(
            "div",
            "pointer-events-none fixed top-0 left-0 z-100 opacity-95 will-change-transform \
             data-drop-invalid:ring-destructive/70 data-drop-invalid:ring-2 data-drop-invalid:opacity-60",
        );
        mark(&el, "data-slot", Some("filters-drag-carry"));
        mark(&el, "aria-hidden", Some("true"));
        set_style(&el, "position", Some("fixed"));
        let clone: HtmlElement = source.clone_node_with_deep(true).expect("ligne copiable").unchecked_into();
        strip(&clone);
        // Les icônes SVG comprises, que `query_all` laisse de côté.
        let parts = clone.get_elements_by_tag_name("*");
        (0..parts.length()).filter_map(|at| parts.item(at)).for_each(|part| strip(&part));
        let clip = element("div", "bg-background overflow-hidden rounded-md");
        let size = |value: f64| (value > 0.0).then(|| format!("{value}px"));
        set_style(&clone, "width", size(rect.width()).as_deref());
        set_style(&clip, "width", size(rect.width()).as_deref());
        set_style(&clip, "height", size(rect.height()).as_deref());
        let badge = element(
            "span",
            "bg-primary text-primary-foreground absolute -end-1.5 -top-1.5 flex size-4 items-center justify-center \
             rounded-full text-[10px] leading-none",
        );
        mark(&badge, "data-slot", Some("filters-drag-copy"));
        badge.set_text_content(Some("+"));
        // Dans `<body>` : une transformation posée sur un parent décalerait une position fixe.
        _ = clip.append_child(&clone);
        _ = el.append_child(&clip);
        _ = el.append_child(&badge);
        _ = body().append_child(&el);
        let carry = Self { el, badge, grab: (x - rect.left(), y - rect.top()) };
        carry.follow(x, y);
        carry
    }

    fn follow(&self, x: f64, y: f64) {
        let (x, y) = (rounded_for_screen(x - self.grab.0), rounded_for_screen(y - self.grab.1));
        set_style(&self.el, "transform", Some(&format!("translate3d({x}px, {y}px, 0)")));
    }
}

// ------------------------------------------------------------------ geste

/// Ce que donnerait un lâcher.
#[derive(Clone, Copy, PartialEq)]
enum Outcome {
    Lands,
    /// La ligne reviendrait où elle était.
    Stays,
    Nowhere,
}

struct Flight {
    surface: Surface,
    carry: Carry,
    landing: Option<Landing>,
    outcome: Outcome,
}

struct Gesture {
    node: String,
    root: HtmlElement,
    source: HtmlElement,
    pointer: i32,
    touch: bool,
    start: (f64, f64),
    last: Option<(f64, f64)>,
    origin: Option<(String, usize)>,
    copy: bool,
    /// Présent une fois l'appui devenu un déplacement.
    flight: Option<Flight>,
}

impl Gesture {
    fn take_off(&mut self) {
        let flight = Flight {
            surface: Surface::measure(&self.root, &self.source),
            carry: Carry::new(&self.source, self.start),
            landing: None,
            outcome: Outcome::Nowhere,
        };
        flight.carry.badge.set_hidden(!self.copy);
        mark(&self.source, "data-dragging", Some(""));
        set_style(&body(), "cursor", Some(if self.copy { "copy" } else { "grabbing" }));
        set_style(&body(), "user-select", Some("none"));
        self.flight = Some(flight);
    }

    /// Cherche la destination sous le dernier point connu, et la montre.
    fn aim(&mut self) {
        let Some((x, y)) = self.last else { return };
        let Some(flight) = &mut self.flight else { return };
        let found = flight.surface.resolve(x, y);
        let stays = found.as_ref().is_some_and(|landing| stays(landing, self.origin.as_ref(), self.copy));
        flight.landing = found.filter(|_| !stays);
        flight.outcome = match flight.landing {
            Some(_) => Outcome::Lands,
            None if stays => Outcome::Stays,
            None => Outcome::Nowhere,
        };
        flight.surface.paint(flight.landing.as_ref());
        mark(&self.source, "data-drop-noop", (flight.outcome == Outcome::Stays).then_some(""));
        mark(&flight.carry.el, "data-drop-invalid", (flight.outcome == Outcome::Nowhere).then_some(""));
        let cursor = match flight.outcome {
            Outcome::Nowhere => "no-drop",
            _ if self.copy => "copy",
            _ => "grabbing",
        };
        set_style(&body(), "cursor", Some(cursor));
    }

    fn set_copy(&mut self, copy: bool) {
        if self.copy != copy {
            self.copy = copy;
            if let Some(flight) = &self.flight {
                flight.carry.badge.set_hidden(!copy);
            }
            // Alt change la réponse : se poser à côté de soi-même ne fait rien, s'y copier ajoute une ligne.
            self.aim();
        }
    }

    /// Le pointeur est près d'un bord : fait défiler d'un pas, et rend vrai s'il reste à défiler.
    fn scroll(&mut self) -> bool {
        let Some((_, y)) = self.last else { return false };
        let scroller = self.flight.as_ref().and_then(|flight| flight.surface.scroller.clone());
        let Some(scroller) = scroller else { return false };
        let rect = scroller.get_bounding_client_rect();
        let (above, below) = (rect.top() + SCROLL_EDGE - y, y - (rect.bottom() - SCROLL_EDGE));
        let delta = if y >= rect.top() && above > 0.0 {
            -SCROLL_STEP * above / SCROLL_EDGE
        } else if y <= rect.bottom() && below > 0.0 {
            SCROLL_STEP * (below / SCROLL_EDGE).min(1.0)
        } else {
            return false;
        };
        let before = scroller.scroll_top();
        scroller.set_scroll_top(before + delta.round() as i32);
        if scroller.scroll_top() == before {
            return false;
        }
        self.aim();
        true
    }
}

impl Drop for Gesture {
    fn drop(&mut self) {
        let Some(flight) = &self.flight else { return };
        flight.surface.paint(None);
        mark(&self.source, "data-dragging", None);
        mark(&self.source, "data-drop-noop", None);
        flight.carry.el.remove();
        set_style(&body(), "cursor", None);
        set_style(&body(), "user-select", None);
    }
}

type Listeners = StoredValue<Vec<SendWrapper<Listener>>>;

/// Le geste en cours dans un constructeur. Il survit à la ligne saisie, mais pas au panneau.
#[derive(Clone, Copy)]
pub(super) struct RowDrag {
    filters: FiltersHandle,
    /// Le panneau entier : la zone d'ajout à la racine est dans son pied.
    root: ElementSlot,
    gesture: StoredValue<Option<SendWrapper<Gesture>>>,
    listeners: Listeners,
    /// Écoute le clic qui suit un lâcher.
    trailing: Listeners,
    hold: Timer,
    quiet: Timer,
    frame: Frame,
}

impl RowDrag {
    pub fn new(filters: FiltersHandle, root: ElementSlot) -> Self {
        let drag = Self {
            filters,
            root,
            gesture: StoredValue::new(None),
            listeners: StoredValue::new(Vec::new()),
            trailing: StoredValue::new(Vec::new()),
            hold: Timer::new(),
            quiet: Timer::new(),
            frame: Frame::new(),
        };
        on_cleanup(move || _ = drag.finish());
        drag
    }

    fn with<R>(self, action: impl FnOnce(&mut Gesture) -> R) -> Option<R> {
        self.gesture.try_update_value(|gesture| gesture.as_mut().map(|gesture| action(gesture))).flatten()
    }

    fn is_flying(self) -> bool {
        self.with(|gesture| gesture.flight.is_some()).unwrap_or(false)
    }

    /// Retire des écouteurs. Remis au prochain tour : l'un d'eux peut être celui qui s'exécute.
    fn release(listeners: Listeners) {
        if let Some(gone) = listeners.try_update_value(std::mem::take).filter(|gone| !gone.is_empty()) {
            microtask(move || drop(gone));
        }
    }

    /// Termine le geste et rend la page à son état d'avant.
    fn finish(self) -> Option<SendWrapper<Gesture>> {
        Self::release(self.listeners);
        self.hold.clear();
        self.frame.cancel();
        self.gesture.try_update_value(Option::take).flatten()
    }

    fn listen<E: JsCast + leptos::wasm_bindgen::convert::FromWasmAbi + 'static>(
        self,
        name: &'static str,
        capture: bool,
        handler: impl Fn(E) + 'static,
    ) {
        let listener = SendWrapper::new(listen::<E>(&window(), name, capture, handler));
        self.listeners.update_value(|listeners| listeners.push(listener));
    }

    /// Un appui sur la poignée d'une ligne.
    pub fn press(self, ev: &PointerEvent, node: &str) {
        if ev.button() != 0 || self.filters.is_locked_untracked() {
            return;
        }
        let Some(root) = self.root.get() else { return };
        let source = current_of(ev).and_then(|handle| handle.closest(ROW).ok().flatten());
        let Some(source) = source.and_then(|row| row.dyn_into::<HtmlElement>().ok()) else { return };
        self.finish();
        let touch = ev.pointer_type() == "touch";
        let origin = source.get_attribute("data-parent-id");
        self.gesture.set_value(Some(SendWrapper::new(Gesture {
            node: node.to_string(),
            origin: origin.map(|parent| (parent, data(&source, "data-index").unwrap_or(0))),
            root,
            source,
            pointer: ev.pointer_id(),
            touch,
            start: (f64::from(ev.client_x()), f64::from(ev.client_y())),
            last: None,
            copy: ev.alt_key(),
            flight: None,
        })));
        self.listen("pointermove", false, move |ev: PointerEvent| self.moved(&ev));
        self.listen("pointerup", false, move |ev: PointerEvent| self.lifted(&ev));
        self.listen("pointercancel", false, move |ev: PointerEvent| {
            if self.owns(&ev) {
                self.finish();
            }
        });
        self.listen("keydown", true, move |ev: KeyboardEvent| match ev.key().as_str() {
            "Escape" if self.is_flying() => {
                // Sans quoi la fenêtre qui contient le constructeur se fermerait sous le geste.
                ev.stop_propagation();
                ev.prevent_default();
                self.finish();
            }
            "Alt" => _ = self.with(|gesture| gesture.set_copy(true)),
            _ => {}
        });
        self.listen("keyup", true, move |ev: KeyboardEvent| {
            if ev.key() == "Alt" {
                self.with(|gesture| gesture.set_copy(false));
            }
        });
        if touch {
            self.hold.start(TOUCH_DELAY, move || {
                self.take_off();
                self.follow();
            });
        }
    }

    /// Un second doigt ne conduit pas le geste du premier.
    fn owns(self, ev: &PointerEvent) -> bool {
        self.with(|gesture| gesture.pointer == ev.pointer_id()).unwrap_or(false)
    }

    fn take_off(self) {
        let scroller = self.with(|gesture| {
            gesture.take_off();
            gesture.flight.as_ref().and_then(|flight| flight.surface.scroller.clone())
        });
        self.listen("blur", false, move |_: Event| _ = self.finish());
        // Un pointeur immobile n'émet rien quand la molette fait glisser les lignes sous lui.
        if let Some(scroller) = scroller.flatten() {
            let aim = move |_: Event| _ = self.with(Gesture::aim);
            let listener = SendWrapper::new(listen_scroll(&scroller, "scroll", true, aim));
            self.listeners.update_value(|listeners| listeners.push(listener));
        }
    }

    fn follow(self) {
        self.with(|gesture| {
            if let (Some((x, y)), Some(flight)) = (gesture.last, &gesture.flight) {
                flight.carry.follow(x, y);
            }
            gesture.aim();
        });
    }

    fn moved(self, ev: &PointerEvent) {
        if !self.owns(ev) {
            return;
        }
        let (x, y) = (f64::from(ev.client_x()), f64::from(ev.client_y()));
        let far = self.with(|gesture| {
            gesture.last = Some((x, y));
            let (from_x, from_y) = gesture.start;
            let travel = (x - from_x).hypot(y - from_y);
            (gesture.flight.is_none(), gesture.touch, travel)
        });
        match far {
            // Le doigt fait défiler la page : l'appui n'est plus à nous.
            Some((true, true, travel)) if travel > MOVE => {
                self.finish();
                return;
            }
            Some((true, true, _)) | None => return,
            Some((true, false, travel)) if travel < MOVE => return,
            Some((true, false, _)) => self.take_off(),
            Some((false, _, _)) => {}
        }
        self.with(|gesture| gesture.set_copy(ev.alt_key()));
        self.follow();
        self.scroll_on();
    }

    fn scroll_on(self) {
        self.frame.request(move || {
            if self.with(Gesture::scroll) == Some(true) {
                self.scroll_on();
            }
        });
    }

    fn lifted(self, ev: &PointerEvent) {
        if !self.owns(ev) {
            return;
        }
        let Some(mut gesture) = self.finish() else { return };
        let copy = gesture.copy;
        let node = std::mem::take(&mut gesture.node);
        let Some(flight) = &mut gesture.flight else { return };
        let landing = flight.landing.take();
        drop(gesture);
        self.mute_click();
        let Some(Landing { parent, index, .. }) = landing else { return };
        if copy {
            self.filters.copy_to(&node, &parent, index);
        } else {
            self.filters.move_to(&node, &parent, index);
        }
    }

    /// Le clic qui suit le lâcher appartient au geste, et non à ce qui se trouve dessous.
    fn mute_click(self) {
        let mute = move |ev: MouseEvent| {
            ev.stop_propagation();
            ev.prevent_default();
            Self::release(self.trailing);
        };
        let listener = SendWrapper::new(listen::<MouseEvent>(&window(), "click", true, mute));
        self.trailing.set_value(vec![listener]);
        self.quiet.start(QUIET, move || Self::release(self.trailing));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(top: f64, bottom: f64, parent: &str, index: usize, depth: usize) -> DropBox {
        DropBox { top, bottom, left: 0.0, right: 100.0, parent: parent.to_string(), index, depth }
    }

    fn aim(zones: &[DropBox], rows: &[DropBox], y: f64) -> Option<(String, usize, Option<Edge>)> {
        resolve(zones.iter(), rows.iter(), 50.0, y).map(|landing| (landing.parent, landing.index, landing.edge))
    }

    #[test]
    fn a_row_is_split_at_its_middle() {
        let rows = [place(0.0, 30.0, "root", 0, 0), place(42.0, 72.0, "root", 1, 0)];
        assert_eq!(aim(&[], &rows, 10.0), Some(("root".into(), 0, Some(Edge::Before))));
        assert_eq!(aim(&[], &rows, 20.0), Some(("root".into(), 1, Some(Edge::After))));
        // L'écart entre deux lignes appartient à l'une ou à l'autre, jamais au vide.
        assert_eq!(aim(&[], &rows, 35.0), Some(("root".into(), 1, Some(Edge::After))));
        assert_eq!(aim(&[], &rows, 37.0), Some(("root".into(), 1, Some(Edge::Before))));
        assert_eq!(aim(&[], &rows, 90.0), None);
        assert_eq!(resolve([].iter(), rows.iter(), 101.0, 10.0), None);
    }

    #[test]
    fn the_deepest_place_wins_and_zones_come_first() {
        let rows = [place(0.0, 100.0, "root", 0, 0), place(20.0, 50.0, "group", 0, 1)];
        assert_eq!(aim(&[], &rows, 25.0), Some(("group".into(), 0, Some(Edge::Before))));
        assert_eq!(aim(&[], &rows, 80.0), Some(("root".into(), 1, Some(Edge::After))));
        let zones = [place(70.0, 100.0, "group", 1, 1)];
        assert_eq!(aim(&zones, &rows, 80.0), Some(("group".into(), 1, None)));
    }

    #[test]
    fn a_drop_beside_oneself_changes_nothing() {
        let origin = ("root".to_string(), 1);
        let landing = |parent: &str, index| Landing { at: 0, edge: None, parent: parent.into(), index };
        assert!(stays(&landing("root", 1), Some(&origin), false));
        assert!(stays(&landing("root", 2), Some(&origin), false));
        assert!(!stays(&landing("root", 0), Some(&origin), false));
        assert!(!stays(&landing("group", 1), Some(&origin), false));
        assert!(!stays(&landing("root", 1), Some(&origin), true));
    }
}
