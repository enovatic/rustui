//! Panneaux redimensionnables : d'après `resizable.tsx` (MIT, shadcn) et react-resizable-panels (MIT, Brian Vaughn).
//!
//! Le pointeur est suivi sur tout le document : une séparation d'un pixel se saisit à quelques pixels près, et le
//! croisement de deux groupes imbriqués se tire dans les deux sens à la fois.

use crate::behavior::{ElementSlot, auto_id};
use crate::cn;
use crate::components::Orientation;
use crate::overlay::dom::{
    Listener, Slot, active_element, cleanup, css, focus, focus_visibly, html, listen, observe_size, prop, px, style_of,
};
use crate::resize::{
    Announced, Cause, Limits, announce, flex_grow, normalize, rescale, resize, same, same_layout, shift, starting,
    tidy, validate,
};
use leptos::context::Provider;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::{
    self, Document, Element, EventTarget, FocusEvent, HtmlElement, KeyboardEvent, MouseEvent, Node, PointerEvent,
};
use send_wrapper::SendWrapper;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;
use std::time::Duration;

/// Part de chaque panneau, en pourcentage, d'après son `id`.
pub type PanelLayout = HashMap<String, f64>;

/// Taille d'un panneau. Un nombre seul compte des pixels, un texte sans unité un pourcentage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PanelSize {
    Px(f64),
    Percent(f64),
    Rem(f64),
    Em(f64),
    Vh(f64),
    Vw(f64),
}

impl From<f64> for PanelSize {
    fn from(size: f64) -> Self {
        Self::Px(size)
    }
}

impl From<i32> for PanelSize {
    fn from(size: i32) -> Self {
        Self::Px(size.into())
    }
}

/// Un suffixe et la taille qu'il construit.
type Unit = (&'static str, fn(f64) -> PanelSize);
/// Une séparation et le rang des deux panneaux voisins.
type Between = (Rc<Separator>, (usize, usize));

impl From<&str> for PanelSize {
    fn from(text: &str) -> Self {
        let size = px(text.trim_start());
        let text = text.trim_end().to_lowercase();
        let units: [Unit; 6] = [
            ("%", Self::Percent),
            ("px", Self::Px),
            ("rem", Self::Rem),
            ("em", Self::Em),
            ("vh", Self::Vh),
            ("vw", Self::Vw),
        ];
        units.iter().find(|(unit, _)| text.ends_with(unit)).map_or(Self::Percent(size), |(_, of)| of(size))
    }
}

impl fmt::Display for PanelSize {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (size, unit) = match self {
            Self::Px(size) => (size, "px"),
            Self::Percent(size) => (size, "%"),
            Self::Rem(size) => (size, "rem"),
            Self::Em(size) => (size, "em"),
            Self::Vh(size) => (size, "vh"),
            Self::Vw(size) => (size, "vw"),
        };
        write!(f, "{size}{unit}")
    }
}

impl PanelSize {
    /// En pourcentage d'un groupe de `total` pixels.
    fn share(self, total: f64, panel: &HtmlElement) -> f64 {
        let viewport = |height: bool| {
            let size = if height { window().inner_height() } else { window().inner_width() };
            size.ok().and_then(|size| size.as_f64()).unwrap_or(0.0)
        };
        let pixels = match self {
            Self::Px(size) => size,
            Self::Percent(size) => size / 100.0 * total,
            Self::Rem(size) => size * px(&css(&style_of(&html()), "font-size")),
            Self::Em(size) => size * px(&css(&style_of(panel), "font-size")),
            Self::Vh(size) => size / 100.0 * viewport(true),
            Self::Vw(size) => size / 100.0 * viewport(false),
        };
        tidy(pixels / total * 100.0)
    }
}

/// Taille mesurée d'un panneau.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PanelExtent {
    pub percent: f64,
    pub pixels: f64,
}

/// Commande un panneau depuis le code : `let menu = PanelHandle::new();` puis `<ResizablePanel handle=menu>`.
#[derive(Clone, Copy)]
pub struct PanelHandle(RwSignal<Option<String>>);

impl Default for PanelHandle {
    fn default() -> Self {
        Self::new()
    }
}

impl PanelHandle {
    pub fn new() -> Self {
        Self(RwSignal::new(None))
    }

    fn find(self) -> Option<(Rc<Group>, usize)> {
        let id = self.0.get_untracked()?;
        groups().into_iter().find_map(|group| {
            let index = group.panels.iter().position(|panel| panel.id == id)?;
            Some((group, index))
        })
    }

    /// Réduit un panneau repliable à sa taille repliée.
    pub fn collapse(self) {
        if let Some((group, index)) = self.find() {
            group.collapse(index);
        }
    }

    /// Rend à un panneau replié la taille qu'il avait.
    pub fn expand(self) {
        if let Some((group, index)) = self.find() {
            group.expand(index);
        }
    }

    pub fn resize(self, size: impl Into<PanelSize>) {
        if let Some((group, index)) = self.find() {
            group.resize(index, size.into(), false);
        }
    }

    pub fn is_collapsed(self) -> bool {
        self.find().is_some_and(|(group, index)| {
            let state = group.state.borrow();
            state.limits[index].is_collapsed_at(state.layout[index])
        })
    }

    pub fn size(self) -> Option<PanelExtent> {
        let (group, index) = self.find()?;
        let percent = group.state.borrow().layout[index];
        Some(PanelExtent { percent, pixels: group.offset_size(&group.panels[index].el) })
    }
}

// ------------------------------------------------------------------ état

#[derive(Clone, Copy, PartialEq)]
struct Rules {
    min: PanelSize,
    max: PanelSize,
    default: Option<PanelSize>,
    collapsible: bool,
    collapsed: PanelSize,
    threshold: Option<PanelSize>,
    /// Garde ses pixels quand le groupe change de taille.
    fixed: bool,
}

struct Panel {
    id: String,
    el: HtmlElement,
    rules: Rules,
    disabled: Signal<bool>,
    grow: RwSignal<Option<f64>>,
    on_resize: Option<Callback<PanelExtent>>,
}

#[derive(Clone, Copy, PartialEq, Default)]
enum Drag {
    #[default]
    Inactive,
    Hover,
    Active,
}

struct Separator {
    id: String,
    el: HtmlElement,
    disabled: Signal<bool>,
    resets: bool,
    announced: RwSignal<Option<(String, Announced)>>,
    drag: RwSignal<Drag>,
}

#[derive(Clone, PartialEq)]
struct State {
    /// Le groupe n'a pas encore de taille, par exemple dans un onglet caché.
    deferred: bool,
    limits: Vec<Limits>,
    size: f64,
    layout: Vec<f64>,
    /// Partage voulu avant que les limites ne s'appliquent, et taille du groupe à ce moment.
    wanted: Vec<f64>,
    wanted_size: f64,
}

struct Cached {
    size: f64,
    layout: Vec<f64>,
    fixed: Vec<bool>,
}

/// Ce que le groupe retient quand des panneaux apparaissent ou disparaissent.
#[derive(Default)]
struct Memory {
    layouts: HashMap<String, Cached>,
    /// Taille avant repli, et taille du groupe à ce moment.
    expanded: HashMap<String, (f64, f64)>,
    told: PanelLayout,
    told_done: PanelLayout,
}

struct Group {
    el: HtmlElement,
    horizontal: bool,
    disabled: bool,
    cursor: bool,
    panels: Vec<Rc<Panel>>,
    separators: Vec<Rc<Separator>>,
    /// Les deux panneaux que chaque séparation sépare.
    between: RefCell<Vec<Between>>,
    state: RefCell<State>,
    memory: Rc<RefCell<Memory>>,
    dragged: RwSignal<bool>,
    /// Le partage est appliqué, au moins une image plus tôt.
    settled: RwSignal<bool>,
    on_change: Option<Callback<PanelLayout>>,
    on_changed: Option<Callback<PanelLayout>>,
}

#[derive(Clone)]
struct Region {
    group: Rc<Group>,
    size: f64,
    panels: (usize, usize),
    separator: Option<Rc<Separator>>,
    rect: Rect,
}

#[derive(Clone)]
struct Pull {
    regions: Vec<Region>,
    start: Vec<(Rc<Group>, Vec<f64>)>,
    at: (f64, f64),
    pointer: i32,
    is_pen: bool,
    /// Côtés où le pointeur a dépassé les limites.
    beyond: u8,
    moved: bool,
}

#[derive(Clone, Default)]
enum Interaction {
    #[default]
    Idle,
    Over(Vec<Region>),
    Pull(Pull),
}

const LEFT: u8 = 1;
const RIGHT: u8 = 2;
const TOP: u8 = 4;
const BOTTOM: u8 = 8;

thread_local! {
    static GROUPS: RefCell<Vec<Rc<Group>>> = const { RefCell::new(Vec::new()) };
    static INTERACTION: RefCell<Interaction> = const { RefCell::new(Interaction::Idle) };
    static LISTENERS: RefCell<Vec<Listener>> = const { RefCell::new(Vec::new()) };
    static SHEET: RefCell<Option<(JsValue, Option<String>)>> = const { RefCell::new(None) };
}

fn groups() -> Vec<Rc<Group>> {
    GROUPS.with_borrow(Clone::clone)
}

fn is_mounted(group: &Rc<Group>) -> bool {
    GROUPS.with_borrow(|groups| groups.iter().any(|other| Rc::ptr_eq(other, group)))
}

fn interaction() -> Interaction {
    INTERACTION.with_borrow(Clone::clone)
}

impl Interaction {
    fn regions(&self) -> &[Region] {
        match self {
            Self::Idle => &[],
            Self::Over(regions) => regions,
            Self::Pull(pull) => &pull.regions,
        }
    }
}

// ------------------------------------------------------------------ mesures

#[derive(Clone, Copy, PartialEq)]
struct Rect {
    left: f64,
    top: f64,
    width: f64,
    height: f64,
}

impl Rect {
    fn of(el: &Element) -> Self {
        let rect = el.get_bounding_client_rect();
        Self { left: rect.left(), top: rect.top(), width: rect.width(), height: rect.height() }
    }

    fn right(self) -> f64 {
        self.left + self.width
    }

    fn bottom(self) -> f64 {
        self.top + self.height
    }

    /// Distance à un point sur chaque axe, nulle à l'intérieur.
    fn distance(self, (x, y): (f64, f64)) -> (f64, f64) {
        let gap = |at: f64, from: f64, to: f64| {
            if at >= from && at <= to { 0.0 } else { (at - from).abs().min((at - to).abs()) }
        };
        (gap(x, self.left, self.right()), gap(y, self.top, self.bottom()))
    }

    /// Élargit une cible trop fine pour être saisie, en la gardant centrée.
    fn reachable(self) -> Self {
        let least = if is_coarse() { 20.0 } else { 10.0 };
        let (wider, taller) = ((least - self.width).max(0.0), (least - self.height).max(0.0));
        Self {
            left: self.left - wider / 2.0,
            top: self.top - taller / 2.0,
            width: self.width + wider,
            height: self.height + taller,
        }
    }

    fn meets(self, other: Self) -> bool {
        self.left < other.right() && self.right() > other.left && self.top < other.bottom() && self.bottom() > other.top
    }
}

fn is_coarse() -> bool {
    thread_local!(static COARSE: Cell<Option<bool>> = const { Cell::new(None) });
    COARSE.get().unwrap_or_else(|| {
        let coarse = window().match_media("(pointer:coarse)").ok().flatten().is_some_and(|query| query.matches());
        COARSE.set(Some(coarse));
        coarse
    })
}

fn offset(el: &HtmlElement, horizontal: bool) -> (i32, i32) {
    if horizontal { (el.offset_left(), el.offset_width()) } else { (el.offset_top(), el.offset_height()) }
}

/// Range des éléments dans l'ordre où on les voit, puis dans celui du document s'ils se superposent.
fn sort_by_place<T>(list: &mut [T], horizontal: bool, el: impl Fn(&T) -> &HtmlElement) {
    list.sort_by(|a, b| {
        let (a, b) = (el(a), el(b));
        offset(a, horizontal).cmp(&offset(b, horizontal)).then_with(|| {
            let place = a.compare_document_position(b);
            if place & Node::DOCUMENT_POSITION_DISCONNECTED != 0 {
                std::cmp::Ordering::Equal
            } else if place & Node::DOCUMENT_POSITION_FOLLOWING != 0 {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Greater
            }
        })
    });
}

impl Group {
    fn offset_size(&self, el: &HtmlElement) -> f64 {
        offset(el, self.horizontal).1.into()
    }

    fn shown_size(&self, el: &HtmlElement) -> f64 {
        let rect = Rect::of(el);
        if self.horizontal { rect.width } else { rect.height }
    }

    /// Rapport entre la taille à l'écran et celle de la mise en page : il change sous un zoom ou une échelle CSS.
    fn scale(&self) -> f64 {
        let (laid_out, shown) = (self.offset_size(&self.el), self.shown_size(&self.el));
        let is_plain = laid_out == 0.0 || shown <= 0.0 || (shown - laid_out).abs() < 1.0;
        if is_plain { 1.0 } else { shown / laid_out }
    }

    /// Pixels que les panneaux se partagent.
    fn measure(&self) -> f64 {
        let scale = self.scale();
        let total = self.panels.iter().fold(0.0, |total, panel| {
            let (exact, rounded) = (self.shown_size(&panel.el) / scale, self.offset_size(&panel.el));
            total + if (exact - rounded).abs() < 1.0 { exact } else { rounded }
        });
        // Pendant une transition, des panneaux qui ne remplissent pas encore le groupe.
        let filled = self.panels.iter().try_fold(0.0, |filled, panel| {
            let style = style_of(&panel.el);
            let grow: f64 = css(&style, "flex-grow").parse().ok()?;
            css(&style, "flex-basis").starts_with("0").then_some(filled + grow)
        });
        match filled {
            Some(filled) if total > 0.0 && filled > 0.0 && filled < 1.0 => total / filled,
            _ => total,
        }
    }

    fn limits(&self, size: f64) -> Vec<Limits> {
        let of = |panel: &Rc<Panel>| {
            let Rules { min, max, default, collapsible, collapsed, threshold, .. } = panel.rules;
            let disabled = panel.disabled.get_untracked();
            if size == 0.0 {
                return Limits { collapsible, disabled, ..Limits::free() };
            }
            let share = |wanted: PanelSize| wanted.share(size, &panel.el);
            Limits {
                min: share(min),
                max: share(max),
                default: default.map(share),
                collapsible,
                collapsed: share(collapsed),
                threshold: threshold.map(share),
                disabled,
            }
        };
        self.panels.iter().map(of).collect()
    }

    fn key(&self) -> String {
        let ids: Vec<&str> = self.panels.iter().map(|panel| panel.id.as_str()).collect();
        ids.join(",")
    }

    fn fixed(&self) -> Vec<bool> {
        self.panels.iter().map(|panel| panel.rules.fixed).collect()
    }

    /// Partage de départ, et taille du groupe pour laquelle il vaut.
    fn opening(&self, size: f64, limits: &[Limits], default: Option<&PanelLayout>) -> (f64, Vec<f64>) {
        if let Some(cached) = self.memory.borrow().layouts.get(&self.key()) {
            if cached.fixed == self.fixed() {
                return (cached.size, cached.layout.clone());
            }
            return (size, rescale(&cached.layout, &cached.fixed, cached.size, size));
        }
        let given = default.filter(|default| default.len() == self.panels.len());
        let given: Option<Vec<f64>> =
            given.and_then(|default| self.panels.iter().map(|panel| default.get(&panel.id).copied()).collect());
        (size, given.unwrap_or_else(|| starting(limits)))
    }

    fn fitted(&self, wanted: &[f64], from: f64, to: f64, limits: &[Limits]) -> Vec<f64> {
        validate(&rescale(wanted, &self.fixed(), from, to), limits)
    }

    /// État recalculé d'après la taille actuelle du groupe, ou rien s'il n'en a pas.
    fn synced(&self, default: Option<&PanelLayout>) -> Option<State> {
        let size = self.measure();
        if size == 0.0 {
            return None;
        }
        let before = self.state.borrow().clone();
        let limits = self.limits(size);
        let (wanted_size, wanted) = if before.deferred {
            let (from, wanted) = self.opening(size, &limits, default);
            (from, normalize(&wanted))
        } else {
            (before.wanted_size, before.wanted)
        };
        let layout = self.fitted(&wanted, wanted_size, size, &limits);
        Some(State { deferred: false, limits, size, layout, wanted, wanted_size })
    }

    fn sync(self: &Rc<Self>, default: Option<&PanelLayout>) {
        let Some(next) = self.synced(default) else { return };
        let changed = {
            let before = self.state.borrow();
            before.deferred
                || before.size != next.size
                || before.limits != next.limits
                || !same_layout(&before.layout, &next.layout)
        };
        if changed {
            let before = self.replace(next);
            self.tell(Some(before), false);
        }
    }

    fn replace(&self, next: State) -> State {
        self.state.replace(next)
    }

    /// Adopte un partage choisi par quelqu'un : c'est lui que les prochains changements de taille conserveront.
    fn choose(&self, layout: Vec<f64>) -> State {
        let mut next = self.state.borrow().clone();
        next.wanted.clone_from(&layout);
        next.wanted_size = next.size;
        next.layout = layout;
        self.replace(next)
    }

    fn pair(&self, separator: &Rc<Separator>) -> Option<(usize, usize)> {
        let between = self.between.borrow();
        between.iter().find(|(other, _)| Rc::ptr_eq(other, separator)).map(|(_, pair)| *pair)
    }

    // -------------------------------------------------------------- annonces

    /// Reporte l'état sur la page, sans prévenir l'appelant.
    fn show(&self) {
        let state = self.state.borrow().clone();
        for (panel, size) in self.panels.iter().zip(&state.layout) {
            let grow = Some(flex_grow(*size));
            // Posé sans attendre le prochain rendu : le groupe peut être mesuré entre les deux.
            let _ = HtmlElement::style(&panel.el).set_property("flex", &format!("{} 1 0px", flex_grow(*size)));
            if panel.grow.try_get_untracked().is_some_and(|current| current != grow) {
                panel.grow.set(grow);
            }
        }
        for (separator, (first, _)) in self.between.borrow().iter() {
            let next = Some((self.panels[*first].id.clone(), announce(&state.layout, &state.limits, *first)));
            if separator.announced.try_get_untracked().is_some_and(|current| current != next) {
                separator.announced.set(next);
            }
        }
    }

    fn named(&self, layout: &[f64]) -> PanelLayout {
        self.panels.iter().zip(layout).map(|(panel, size)| (panel.id.clone(), *size)).collect()
    }

    fn tell(self: &Rc<Self>, before: Option<State>, is_first: bool) {
        self.show();
        let state = self.state.borrow().clone();
        if state.deferred || self.panels.is_empty() {
            return;
        }
        self.settle();
        if !is_first {
            let cached = Cached { size: state.wanted_size, layout: state.wanted.clone(), fixed: self.fixed() };
            let mut memory = self.memory.borrow_mut();
            memory.layouts.insert(self.key(), cached);
            if let Some(before) = before.filter(|before| !before.deferred && before.layout.len() == state.layout.len())
            {
                for (index, limits) in state.limits.iter().enumerate() {
                    if limits.is_collapsed_at(state.layout[index]) && !limits.is_collapsed_at(before.layout[index]) {
                        memory.expanded.insert(self.panels[index].id.clone(), (before.layout[index], before.size));
                    }
                }
            }
        }
        let is_done = match &*INTERACTION.with_borrow(|now| SendWrapper::new(now.clone())) {
            Interaction::Pull(pull) => !pull.regions.iter().any(|region| Rc::ptr_eq(&region.group, self)),
            _ => true,
        };
        let layout = self.named(&state.layout);
        let changed = |told: &mut PanelLayout| {
            let is_same = told.len() == layout.len()
                && layout.iter().all(|(id, size)| told.get(id).is_some_and(|before| same(*before, *size)));
            if !is_same {
                told.clone_from(&layout);
            }
            !is_same
        };
        if changed(&mut self.memory.borrow_mut().told)
            && let Some(on_change) = self.on_change
        {
            on_change.run(layout.clone());
        }
        if is_done
            && changed(&mut self.memory.borrow_mut().told_done)
            && let Some(on_changed) = self.on_changed
        {
            on_changed.run(layout.clone());
        }
    }

    /// Deux images après le premier partage : une transition CSS ne doit pas animer l'arrivée de la page.
    fn settle(&self) {
        let settled = self.settled;
        if settled.try_get_untracked() == Some(false) {
            request_animation_frame(move || {
                request_animation_frame(move || {
                    settled.try_set(true);
                });
            });
        }
    }

    // -------------------------------------------------------------- commandes

    /// Déplace une séparation au clavier.
    fn step(self: &Rc<Self>, separator: &Rc<Separator>, delta: f64) {
        let State { deferred, limits, layout, .. } = self.state.borrow().clone();
        let Some(pair) = self.pair(separator).filter(|_| !deferred) else { return };
        let next = validate(&shift(delta, &layout, &limits, pair, &layout, Cause::Key), &limits);
        if !same_layout(&layout, &next) {
            let before = self.choose(next);
            self.tell(Some(before), false);
        }
    }

    fn set_size(self: &Rc<Self>, index: usize, state: State, size: f64, partial: bool) {
        if size == state.layout[index] {
            return;
        }
        let next = validate(&resize(index, size, &state.layout, &state.limits, partial), &state.limits);
        let is_stale = state != *self.state.borrow();
        if is_stale || !same_layout(&state.layout, &next) {
            let before = self.replace(state);
            self.choose(next);
            self.tell(Some(before), false);
        }
    }

    fn current(&self) -> State {
        self.synced(None).unwrap_or_else(|| self.state.borrow().clone())
    }

    fn resize(self: &Rc<Self>, index: usize, size: PanelSize, _by_user: bool) {
        let state = self.current();
        if state.size > 0.0 {
            let size = size.share(state.size, &self.panels[index].el);
            self.set_size(index, state, size, false);
        }
    }

    fn collapse(self: &Rc<Self>, index: usize) {
        let state = self.current();
        let (limits, size) = (&state.limits[index], state.layout[index]);
        if limits.collapsible && size != limits.collapsed {
            let collapsed = limits.collapsed;
            self.memory.borrow_mut().expanded.insert(self.panels[index].id.clone(), (size, state.size));
            self.set_size(index, state, collapsed, false);
        }
    }

    /// Taille à laquelle déplier un panneau.
    fn expanded_size(&self, index: usize, state: &State) -> f64 {
        let memory = self.memory.borrow();
        let panel = &self.panels[index];
        match memory.expanded.get(&panel.id) {
            Some((size, from)) if panel.rules.fixed && *from > 0.0 && state.size > 0.0 && *from != state.size => {
                tidy(size * from / state.size)
            }
            Some((size, _)) => *size,
            None => state.limits[index].min,
        }
    }

    fn expand(self: &Rc<Self>, index: usize) {
        let state = self.current();
        let limits = &state.limits[index];
        if limits.collapsible && state.layout[index] == limits.collapsed {
            let size = self.expanded_size(index, &state);
            self.set_size(index, state, if size == 0.0 { 1.0 } else { size }, true);
        }
    }

    // -------------------------------------------------------------- zones à saisir

    /// Zones où le pointeur saisit une limite : la séparation si elle existe, sinon l'espace entre deux panneaux.
    fn regions(self: &Rc<Self>, even_disabled: bool) -> Vec<Region> {
        let children = self.el.children();
        let mut children: Vec<HtmlElement> =
            (0..children.length()).filter_map(|at| children.item(at)?.dyn_into().ok()).collect();
        sort_by_place(&mut children, self.horizontal, |el| el);
        let enabled: Vec<bool> = children
            .iter()
            .filter(|el| el.has_attribute("data-panel"))
            .map(|el| !el.has_attribute("data-disabled"))
            .collect();
        let (first, last) = (enabled.iter().position(|on| *on), enabled.iter().rposition(|on| *on));
        if !even_disabled && first == last {
            return Vec::new();
        }
        let edge = |rect: Rect, end: bool| match (self.horizontal, end) {
            (true, false) => Rect { width: 0.0, ..rect },
            (true, true) => Rect { left: rect.right(), width: 0.0, ..rect },
            (false, false) => Rect { height: 0.0, ..rect },
            (false, true) => Rect { top: rect.bottom(), height: 0.0, ..rect },
        };
        type Target = (Option<Rc<Separator>>, Rect);
        let of = |separator: &Rc<Separator>| (Some(separator.clone()), Rect::of(&separator.el));
        let mut regions = Vec::new();
        let mut size = None;
        let (mut rank, mut blocked, mut is_mixed) = (None::<usize>, false, false);
        let mut previous = None::<(usize, Rect)>;
        let mut pending: Vec<Rc<Separator>> = Vec::new();
        for child in &children {
            if child.has_attribute("data-panel") {
                let at = rank.map_or(0, |rank| rank + 1);
                rank = Some(at);
                let Some(index) = self.panels.iter().position(|panel| panel.el == *child) else { continue };
                let rect = Rect::of(child);
                if let Some((before, before_rect)) = previous {
                    let targets: Vec<Target> = match (is_mixed, pending.as_slice()) {
                        (true, []) => vec![(None, edge(before_rect, true)), (None, edge(rect, false))],
                        (true, [one]) => {
                            let place = Rect::of(&one.el);
                            let center = (place.left + place.width / 2.0, place.top + place.height / 2.0);
                            let gap = |rect: Rect| {
                                let (x, y) = rect.distance(center);
                                if self.horizontal { x } else { y }
                            };
                            let is_near_first = gap(before_rect) <= gap(rect);
                            vec![
                                of(one),
                                (None, if is_near_first { edge(rect, false) } else { edge(before_rect, true) }),
                            ]
                        }
                        (false, []) if self.horizontal => {
                            let left = before_rect.right();
                            vec![(None, Rect { left, width: rect.left - left, ..rect })]
                        }
                        (false, []) => {
                            let top = before_rect.bottom();
                            vec![(None, Rect { top, height: rect.top - top, ..rect })]
                        }
                        (_, separators) => separators.iter().map(of).collect(),
                    };
                    for (separator, rect) in targets {
                        let is_outside = first.is_none_or(|first| at <= first) || last.is_none_or(|last| at > last);
                        if even_disabled || !blocked && !is_outside {
                            let size = *size.get_or_insert_with(|| self.measure() * self.scale());
                            let (group, rect) = (self.clone(), rect.reachable());
                            regions.push(Region { group, size, panels: (before, index), separator, rect });
                        }
                        blocked = false;
                    }
                }
                is_mixed = false;
                previous = Some((index, rect));
                pending.clear();
            } else if child.has_attribute("data-separator") {
                blocked |= child.has_attribute("aria-disabled");
                match self.separators.iter().find(|separator| separator.el == *child) {
                    Some(separator) => pending.push(separator.clone()),
                    None => {
                        previous = None;
                        pending.clear();
                    }
                }
            } else {
                is_mixed = true;
            }
        }
        regions
    }
}

/// Zone de chaque groupe qui se trouve sous le pointeur.
fn regions_at(ev: &MouseEvent) -> Vec<Region> {
    let point = (f64::from(ev.client_x()), f64::from(ev.client_y()));
    let target = ev.target();
    let of = |group: Rc<Group>| {
        if group.disabled || !group.el.is_connected() {
            return None;
        }
        // Mesurer chaque panneau coûte : un groupe loin du pointeur est écarté d'abord.
        let (x, y) = Rect::of(&group.el).distance(point);
        if x > 20.0 || y > 20.0 {
            return None;
        }
        let rank = |region: &Region| {
            let (x, y) = region.rect.distance(point);
            if group.horizontal { (x, y) } else { (y, x) }
        };
        let mut best: Option<((f64, f64), Region)> = None;
        for region in group.regions(false) {
            let at = rank(&region);
            if best.as_ref().is_none_or(|(nearest, _)| at.0 < nearest.0 || at.0 == nearest.0 && at.1 <= nearest.1) {
                best = Some((at, region));
            }
        }
        let (at, region) = best?;
        (at == (0.0, 0.0) && is_reachable(&group.el, region.rect, target.as_ref())).then_some(region)
    };
    groups().into_iter().filter_map(of).collect()
}

/// Faux si autre chose recouvre la zone : une fenêtre, un menu ouvert.
fn is_reachable(group: &HtmlElement, zone: Rect, target: Option<&EventTarget>) -> bool {
    let Some(target) = target.and_then(|target| target.dyn_ref::<HtmlElement>()) else { return true };
    let covers = |around: &str, shown: &str| {
        let above = target.closest(around).ok().flatten();
        above.is_some_and(|above| !above.contains(Some(group)) && above.matches(shown).unwrap_or(false))
    };
    if covers("dialog", ":modal") || covers("[popover]", ":popover-open") {
        return false;
    }
    if target.contains(Some(group)) || group.contains(Some(target)) || !target.is_connected() {
        return true;
    }
    if !is_above(target, group) {
        return true;
    }
    let mut at: Option<Element> = Some(target.clone().into());
    while let Some(el) = at {
        if el.contains(Some(group)) {
            return true;
        }
        if Rect::of(&el).meets(zone) {
            return false;
        }
        at = el.parent_element();
    }
    true
}

/// Vrai si `a` est peint devant `b`.
///
/// D'après stacking-order, de Rich Harris (MIT), repris dans react-resizable-panels.
fn is_above(a: &Element, b: &Element) -> bool {
    let line = |el: &Element| {
        let mut line = vec![el.clone()];
        while let Some(parent) = line.last().and_then(parent_of) {
            line.push(parent);
        }
        line
    };
    let (mut above, mut below) = (line(a), line(b));
    let mut common = None;
    while above.last().is_some() && above.last() == below.last() {
        common = above.pop();
        below.pop();
    }
    let Some(common) = common else { return false };
    let depth = |line: &[Element]| -> f64 {
        let context = line.iter().rev().find(|el| makes_stack(el));
        context.and_then(|el| css(&style_of(el), "z-index").parse().ok()).unwrap_or(0.0)
    };
    let (front, back) = (depth(&above), depth(&below));
    if front != back {
        return front > back;
    }
    let children = common.children();
    let place = |el: Option<&Element>| (0..children.length()).find(|at| children.item(*at).as_ref() == el);
    place(above.last()) > place(below.last())
}

fn parent_of(el: &Element) -> Option<Element> {
    el.parent_element().or_else(|| prop(&el.get_root_node(), "host").dyn_into().ok())
}

/// Vrai si l'élément ouvre un contexte d'empilement.
fn makes_stack(el: &Element) -> bool {
    let style = style_of(el);
    let is = |property: &str, plain: &str| {
        let value = css(&style, property);
        !value.is_empty() && value != plain
    };
    let in_flex = || {
        let display = css(&style_of(&parent_of(el).unwrap_or_else(|| el.clone())), "display");
        display == "flex" || display == "inline-flex"
    };
    const HINTS: [&str; 6] = ["position", "opacity", "transform", "mix-blend-mode", "filter", "isolation"];
    css(&style, "position") == "fixed"
        || is("z-index", "auto") && (is("position", "static") || in_flex())
        || css(&style, "opacity").parse::<f64>().is_ok_and(|opacity| opacity < 1.0)
        || is("transform", "none")
        || is("mix-blend-mode", "normal")
        || is("filter", "none")
        || css(&style, "isolation") == "isolate"
        || css(&style, "will-change").split(", ").any(|hint| HINTS.contains(&hint))
}

// ------------------------------------------------------------------ pointeur

fn set_interaction(next: Interaction) {
    let before = INTERACTION.replace(next.clone());
    if let Interaction::Pull(pull) = &before
        && pull.moved
        && !matches!(next, Interaction::Pull(_))
    {
        // Le focus reste après un clic, pas après un déplacement.
        for separator in pull.regions.iter().filter_map(|region| region.separator.as_ref()) {
            if active_element().as_ref() == Some(&separator.el) {
                let _ = separator.el.blur();
            }
        }
        ignore_next_click();
    }
    show_interaction(&next);
}

fn show_interaction(now: &Interaction) {
    let state = if matches!(now, Interaction::Pull(_)) { Drag::Active } else { Drag::Hover };
    for group in groups() {
        for separator in &group.separators {
            let is_held = |region: &Region| region.separator.as_ref().is_some_and(|other| Rc::ptr_eq(other, separator));
            let next = if now.regions().iter().any(is_held) { state } else { Drag::Inactive };
            if separator.drag.try_get_untracked().is_some_and(|current| current != next) {
                separator.drag.set(next);
            }
        }
        let is_dragged = state == Drag::Active && now.regions().iter().any(|region| Rc::ptr_eq(&region.group, &group));
        if group.dragged.try_get_untracked().is_some_and(|current| current != is_dragged) {
            group.dragged.set(is_dragged);
        }
    }
    show_cursor(now);
}

/// Relâcher après un déplacement ne doit pas cliquer sur ce qui se trouve dessous.
fn ignore_next_click() {
    let click = listen(&document(), "click", true, |ev: MouseEvent| {
        ev.prevent_default();
        ev.stop_propagation();
    });
    set_timeout(move || drop(click), Duration::ZERO);
}

fn cursor(now: &Interaction) -> Option<&'static str> {
    let groups = || now.regions().iter().map(|region| &region.group).filter(|group| group.cursor);
    let (across, down) = (groups().any(|group| group.horizontal), groups().any(|group| !group.horizontal));
    if !across && !down {
        return None;
    }
    let agent = window().navigator().user_agent().unwrap_or_default();
    if !(agent.contains("Chrome") || agent.contains("Firefox")) {
        return Some(if across && down {
            "grab"
        } else if across {
            "col-resize"
        } else {
            "row-resize"
        });
    }
    if let Interaction::Pull(pull) = now {
        let side = |side: u8| pull.beyond & side != 0;
        let limit = match (side(LEFT), side(RIGHT), side(TOP), side(BOTTOM)) {
            (true, _, true, _) => "se-resize",
            (true, _, _, true) => "ne-resize",
            (true, ..) => "e-resize",
            (_, true, true, _) => "sw-resize",
            (_, true, _, true) => "nw-resize",
            (_, true, ..) => "w-resize",
            (_, _, true, _) => "s-resize",
            (.., true) => "n-resize",
            _ => "",
        };
        if !limit.is_empty() {
            return Some(limit);
        }
    }
    Some(if across && down {
        "move"
    } else if across {
        "ew-resize"
    } else {
        "ns-resize"
    })
}

/// Le curseur vaut pour toute la page : pendant un déplacement, le pointeur sort souvent de la séparation.
fn show_cursor(now: &Interaction) {
    let rule = cursor(now).map(|cursor| format!("*, *:hover {{cursor: {cursor} !important; }}"));
    SHEET.with_borrow_mut(|sheet| {
        if sheet.is_none() {
            if rule.is_none() {
                return;
            }
            let Some(created) = new_sheet() else { return };
            *sheet = Some((created, None));
        }
        let Some((sheet, current)) = sheet else { return };
        if *current != rule {
            let replace: Option<js_sys::Function> = prop(sheet, "replaceSync").dyn_into().ok();
            let text = JsValue::from(rule.as_deref().unwrap_or_default());
            let _ = replace.map(|replace| replace.call1(sheet, &text));
            *current = rule;
        }
    });
}

fn new_sheet() -> Option<JsValue> {
    let kind: js_sys::Function = prop(&window(), "CSSStyleSheet").dyn_into().ok()?;
    let sheets = prop(&document(), "adoptedStyleSheets");
    let push: js_sys::Function = prop(&sheets, "push").dyn_into().ok()?;
    let sheet = js_sys::Reflect::construct(&kind, &js_sys::Array::new()).ok()?;
    push.call1(&sheets, &sheet).ok()?;
    Some(sheet)
}

fn is_same_pointer(pull: &Pull, ev: &PointerEvent) -> bool {
    // Un stylet change parfois d'identifiant en revenant à portée.
    pull.pointer == ev.pointer_id() || pull.is_pen && ev.pointer_type() == "pen"
}

fn on_press(ev: PointerEvent) {
    if ev.default_prevented() || ev.pointer_type() == "mouse" && ev.button() > 0 {
        return;
    }
    if let Interaction::Pull(pull) = interaction() {
        if is_same_pointer(&pull, &ev) {
            release(&pull);
        }
        return;
    }
    let regions = regions_at(&ev);
    if regions.is_empty() {
        return;
    }
    if let Some(separator) = regions.iter().find_map(|region| region.separator.as_ref()) {
        focus_visibly(&separator.el, false);
    }
    let mut start: Vec<(Rc<Group>, Vec<f64>)> = Vec::new();
    for Region { group, .. } in &regions {
        if is_mounted(group) && !start.iter().any(|(other, _)| Rc::ptr_eq(other, group)) {
            start.push((group.clone(), group.state.borrow().layout.clone()));
        }
    }
    set_interaction(Interaction::Pull(Pull {
        regions,
        start,
        at: (ev.client_x().into(), ev.client_y().into()),
        pointer: ev.pointer_id(),
        is_pen: ev.pointer_type() == "pen",
        beyond: 0,
        moved: false,
    }));
    ev.prevent_default();
}

fn on_move(ev: PointerEvent) {
    if ev.default_prevented() {
        return;
    }
    match interaction() {
        Interaction::Pull(pull) => {
            if !is_same_pointer(&pull, &ev) {
                return;
            }
            if ev.buttons() == 0 {
                // Le bouton a été relâché hors de la page.
                return release(&pull);
            }
            for separator in pull.regions.iter().filter_map(|region| region.separator.as_ref()) {
                if separator.el.is_connected() && !separator.el.has_pointer_capture(ev.pointer_id()) {
                    let _ = separator.el.set_pointer_capture(ev.pointer_id());
                }
            }
            drag(pull, &ev, Phase::Move);
        }
        now => {
            let regions = regions_at(&ev);
            let is_same = |a: &Region, b: &Region| {
                Rc::ptr_eq(&a.group, &b.group)
                    && a.panels == b.panels
                    && match (&a.separator, &b.separator) {
                        (Some(a), Some(b)) => Rc::ptr_eq(a, b),
                        (None, None) => true,
                        _ => false,
                    }
            };
            let before = now.regions();
            if regions.is_empty() {
                if matches!(now, Interaction::Over(_)) {
                    set_interaction(Interaction::Idle);
                }
            } else if before.len() != regions.len() || !before.iter().zip(&regions).all(|(a, b)| is_same(a, b)) {
                set_interaction(Interaction::Over(regions));
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Move,
    /// Le pointeur a quitté la page : la séparation va jusqu'au bout.
    Leave,
    Release,
}

fn drag(pull: Pull, ev: &MouseEvent, phase: Phase) {
    let (x, y) = (f64::from(ev.client_x()), f64::from(ev.client_y()));
    let mut beyond = 0;
    let mut changed = Vec::new();
    for Region { group, size, panels, .. } in pull.regions.iter().filter(|_| phase != Phase::Release) {
        let (at, from) = if group.horizontal { (x, pull.at.0) } else { (y, pull.at.1) };
        let delta = match phase {
            Phase::Leave if at < 0.0 => -100.0,
            Phase::Leave => 100.0,
            _ => (at - from) / size * 100.0,
        };
        let Some((_, start)) = pull.start.iter().find(|(other, _)| Rc::ptr_eq(other, group)) else { continue };
        if !is_mounted(group) {
            continue;
        }
        let State { limits, layout, .. } = group.state.borrow().clone();
        let next = shift(delta, start, &limits, *panels, &layout, Cause::Pointer);
        if !same_layout(&next, &layout) {
            changed.push((group.clone(), group.choose(next)));
        } else if delta != 0.0 && group.cursor {
            beyond |= match (group.horizontal, delta < 0.0) {
                (true, true) => LEFT,
                (true, false) => RIGHT,
                (false, true) => TOP,
                (false, false) => BOTTOM,
            };
        }
    }
    // Sans mouvement sur un axe, son curseur ne change pas.
    let keep = |moved: i32, sides: u8| if moved == 0 { pull.beyond & sides } else { beyond & sides };
    let next = Pull {
        beyond: keep(ev.movement_x(), LEFT | RIGHT) | keep(ev.movement_y(), TOP | BOTTOM),
        moved: pull.moved || (x, y) != pull.at,
        ..pull
    };
    let next = Interaction::Pull(next);
    INTERACTION.set(next.clone());
    show_interaction(&next);
    for (group, before) in changed {
        group.tell(Some(before), false);
    }
}

/// Termine un déplacement et prévient les groupes que leur partage est définitif.
fn release(pull: &Pull) {
    set_interaction(Interaction::Idle);
    for Region { group, .. } in &pull.regions {
        if is_mounted(group) {
            let state = group.state.borrow().clone();
            group.tell(Some(state), false);
        }
    }
}

fn complete(ev: &MouseEvent) {
    if let Interaction::Pull(pull) = interaction() {
        drag(pull, ev, Phase::Release);
        if let Interaction::Pull(pull) = interaction() {
            release(&pull);
        }
    }
}

fn on_reset(ev: MouseEvent) {
    if ev.default_prevented() {
        return;
    }
    for Region { group, panels: (first, second), separator, .. } in regions_at(&ev) {
        if !separator.is_some_and(|separator| separator.resets) {
            continue;
        }
        let default = [first, second].into_iter().find_map(|at| Some((at, group.panels[at].rules.default?)));
        if let Some((index, size)) = default {
            group.resize(index, size, true);
            ev.prevent_default();
        }
    }
}

fn watch_page() -> Vec<Listener> {
    let page: Document = document();
    let end = |ev: PointerEvent| {
        if let Interaction::Pull(pull) = interaction()
            && is_same_pointer(&pull, &ev)
        {
            release(&pull);
        }
    };
    vec![
        listen(&page, "contextmenu", true, |ev: MouseEvent| {
            if !ev.default_prevented() {
                complete(&ev);
            }
        }),
        listen(&page, "dblclick", true, on_reset),
        listen(&page, "lostpointercapture", true, move |ev: PointerEvent| {
            let Interaction::Pull(pull) = interaction() else { return };
            let separators = || pull.regions.iter().filter_map(|region| region.separator.as_ref());
            let target = ev.target().and_then(|target| target.dyn_into::<HtmlElement>().ok());
            // Deux séparations tirées ensemble se prennent la capture l'une à l'autre.
            let is_ours = separators().any(|separator| Some(&separator.el) == target.as_ref());
            if is_ours && !separators().any(|separator| separator.el.has_pointer_capture(ev.pointer_id())) {
                end(ev);
            }
        }),
        listen(&page, "pointercancel", true, end),
        listen(&page, "pointerdown", true, on_press),
        listen(&page, "pointerleave", false, |ev: PointerEvent| {
            if let Interaction::Pull(pull) = interaction()
                && is_same_pointer(&pull, &ev)
            {
                drag(pull, &ev, Phase::Leave);
            }
        }),
        listen(&page, "pointermove", false, on_move),
        listen(&page, "pointerout", false, |ev: PointerEvent| {
            // Entrer dans un cadre n'envoie aucun autre évènement.
            let next = ev.related_target().and_then(|next| next.dyn_into::<HtmlElement>().ok());
            if next.is_some_and(|next| next.local_name() == "iframe") && matches!(interaction(), Interaction::Over(_)) {
                set_interaction(Interaction::Idle);
            }
        }),
        listen(&page, "pointerup", true, |ev: PointerEvent| {
            if ev.default_prevented() || ev.pointer_type() == "mouse" && ev.button() > 0 {
                return;
            }
            if let Interaction::Pull(pull) = interaction()
                && is_same_pointer(&pull, &ev)
            {
                complete(&ev);
                ev.prevent_default();
            }
        }),
        listen(&window(), "blur", false, |ev: FocusEvent| {
            if ev.target() == ev.current_target()
                && let Interaction::Pull(pull) = interaction()
            {
                release(&pull);
            }
        }),
        listen(&window(), "pagehide", false, |_: web_sys::Event| {
            if let Interaction::Pull(pull) = interaction() {
                release(&pull);
            }
        }),
    ]
}

// ------------------------------------------------------------------ clavier

fn on_key(ev: &KeyboardEvent, group: &Rc<Group>, separator: &Rc<Separator>) {
    let horizontal = group.horizontal;
    let move_by = |along: bool, delta: f64| {
        if along {
            group.step(separator, delta);
        }
    };
    match ev.key().as_str() {
        "ArrowDown" => move_by(!horizontal, 5.0),
        "ArrowUp" => move_by(!horizontal, -5.0),
        "ArrowRight" => move_by(horizontal, 5.0),
        "ArrowLeft" => move_by(horizontal, -5.0),
        "End" => group.step(separator, 100.0),
        "Home" => group.step(separator, -100.0),
        "Enter" => {
            let Some((first, _)) = group.pair(separator) else { return ev.prevent_default() };
            let state = group.state.borrow().clone();
            let limits = &state.limits[first];
            if limits.collapsible {
                let size = state.layout[first];
                let next = if size == limits.collapsed { group.expanded_size(first, &state) } else { limits.collapsed };
                group.step(separator, next - size);
            }
        }
        "F6" => {
            let enabled: Vec<&Rc<Separator>> =
                group.separators.iter().filter(|separator| !separator.disabled.get_untracked()).collect();
            let Some(at) = enabled.iter().position(|other| Rc::ptr_eq(other, separator)) else { return };
            let next = if ev.shift_key() { at + enabled.len() - 1 } else { at + 1 } % enabled.len();
            focus(&enabled[next].el, true);
        }
        _ => return,
    }
    ev.prevent_default();
}

// ------------------------------------------------------------------ composants

#[derive(Clone, Copy)]
struct GroupContext {
    /// Incrémenté quand un panneau ou une séparation arrive, part ou change de place.
    changes: RwSignal<u32>,
    panels: StoredValue<Vec<SendWrapper<Rc<Panel>>>>,
    separators: StoredValue<Vec<SendWrapper<Rc<Separator>>>>,
    orientation: Signal<Orientation>,
    default: StoredValue<Option<PanelLayout>>,
    disable_cursor: Signal<bool>,
    is_laid_out: StoredValue<bool>,
}

impl GroupContext {
    fn changed(self) {
        self.changes.try_update(|changes| *changes += 1);
    }

    /// L'élément laisse passer le défilement dans l'autre sens que celui des panneaux.
    fn touch_action(self) -> &'static str {
        if self.orientation.get() == Orientation::Horizontal { "pan-y" } else { "pan-x" }
    }
}

/// Monte le groupe tel qu'il est maintenant. Rappelé quand sa composition change.
fn mount(group: Group, context: GroupContext) {
    let size = group.measure();
    let limits = group.limits(size);
    let default = context.default.get_value();
    let (from, wanted) = group.opening(size, &limits, default.as_ref());
    let layout = group.fitted(&wanted, from, size, &limits);
    group.state.replace(State {
        deferred: size == 0.0,
        limits,
        size,
        layout,
        wanted: normalize(&wanted),
        wanted_size: from,
    });
    let group = Rc::new(group);
    let between =
        group.regions(true).into_iter().filter_map(|region| Some((region.separator?, region.panels))).collect();
    group.between.replace(between);
    GROUPS.with_borrow_mut(|groups| groups.push(group.clone()));
    if LISTENERS.with_borrow(Vec::is_empty) {
        LISTENERS.set(watch_page());
    }
    context.is_laid_out.set_value(true);
    group.tell(None, true);

    let (own, default_of_sync) = (group.clone(), default.clone());
    observe_size(&group.el, move || own.sync(default_of_sync.as_ref()));
    for panel in &group.panels {
        let (own, panel, default) = (group.clone(), panel.clone(), default.clone());
        observe_size(&panel.el.clone(), move || {
            if own.state.borrow().deferred {
                own.sync(default.as_ref());
            }
            if let Some(on_resize) = panel.on_resize {
                let (pixels, exact) = (own.offset_size(&panel.el), own.shown_size(&panel.el) / own.scale());
                let size = if exact > 0.0 && (exact - pixels).abs() < 1.0 { exact } else { pixels };
                on_resize.run(PanelExtent { percent: tidy(size / own.measure() * 100.0), pixels });
            }
        });
    }
    let own = group.clone();
    crate::overlay::dom::hold(listen(&group.el, "focusin", false, move |ev: FocusEvent| {
        // Les panneaux ont pu changer de place sans être recréés, par exemple dans une liste réordonnée.
        let target = ev.target().and_then(|target| target.dyn_into::<HtmlElement>().ok());
        let is_ours = own.separators.iter().any(|separator| Some(&separator.el) == target.as_ref());
        let places: Vec<(i32, i32)> = own.panels.iter().map(|panel| offset(&panel.el, own.horizontal)).collect();
        if is_ours && own.offset_size(&own.el) > 0.0 && !places.is_sorted() {
            context.changed();
        }
    }));
    cleanup(move || {
        GROUPS.with_borrow_mut(|groups| groups.retain(|other| !Rc::ptr_eq(other, &group)));
        forget(&group);
        if GROUPS.with_borrow(Vec::is_empty) {
            LISTENERS.take();
        }
    });
}

/// Retire un groupe démonté du geste en cours.
fn forget(group: &Rc<Group>) {
    let now = interaction();
    let is_other = |region: &Region| !Rc::ptr_eq(&region.group, group);
    if now.regions().iter().all(is_other) {
        return;
    }
    let regions: Vec<Region> = now.regions().iter().filter(|region| is_other(region)).cloned().collect();
    set_interaction(match now {
        _ if regions.is_empty() => Interaction::Idle,
        Interaction::Pull(mut pull) => {
            pull.start.retain(|(other, _)| !Rc::ptr_eq(other, group));
            Interaction::Pull(Pull { regions, beyond: 0, ..pull })
        }
        _ => Interaction::Over(regions),
    });
}

/// Groupe de panneaux, côte à côte ou l'un sous l'autre.
#[component]
pub fn ResizablePanelGroup(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] id: MaybeProp<String>,
    #[prop(into, optional)] orientation: Signal<Orientation>,
    /// Parts de départ, en pourcentage, d'après l'`id` des panneaux.
    #[prop(into, optional)]
    default_layout: Option<PanelLayout>,
    /// Appelé à chaque changement, y compris pendant le déplacement.
    #[prop(into, optional)]
    on_layout_change: Option<Callback<PanelLayout>>,
    /// Appelé une fois la séparation relâchée : le bon moment pour enregistrer.
    #[prop(into, optional)]
    on_layout_changed: Option<Callback<PanelLayout>>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    /// Garde le curseur de la page pendant un déplacement.
    #[prop(into, optional)]
    disable_cursor: MaybeProp<bool>,
    children: Children,
) -> impl IntoView {
    let slot = ElementSlot::new();
    let place = Slot::new();
    let dragged = RwSignal::new(false);
    let settled = RwSignal::new(false);
    let context = GroupContext {
        changes: RwSignal::new(0),
        panels: StoredValue::new(Vec::new()),
        separators: StoredValue::new(Vec::new()),
        orientation,
        default: StoredValue::new(default_layout),
        disable_cursor: Signal::derive(move || disable_cursor.get().unwrap_or(false)),
        is_laid_out: StoredValue::new(false),
    };
    Effect::new(move |memory: Option<SendWrapper<Rc<RefCell<Memory>>>>| {
        let memory = memory.unwrap_or_else(|| SendWrapper::new(Rc::default()));
        context.changes.track();
        let horizontal = orientation.get() == Orientation::Horizontal;
        let (disabled, cursor) = (disabled.get().unwrap_or(false), !context.disable_cursor.get());
        let Some(el) = place.get() else { return memory };
        let mut panels: Vec<Rc<Panel>> =
            context.panels.with_value(|panels| panels.iter().map(|panel| (**panel).clone()).collect());
        let mut separators: Vec<Rc<Separator>> = context
            .separators
            .with_value(|separators| separators.iter().map(|separator| (**separator).clone()).collect());
        if panels.is_empty() {
            return memory;
        }
        for panel in &panels {
            panel.disabled.track();
        }
        sort_by_place(&mut panels, horizontal, |panel| &panel.el);
        sort_by_place(&mut separators, horizontal, |separator| &separator.el);
        let group = Group {
            el,
            horizontal,
            disabled,
            cursor,
            panels,
            separators,
            between: RefCell::default(),
            state: RefCell::new(State {
                deferred: true,
                limits: Vec::new(),
                size: 0.0,
                layout: Vec::new(),
                wanted: Vec::new(),
                wanted_size: 0.0,
            }),
            memory: (*memory).clone(),
            dragged,
            settled,
            on_change: on_layout_change,
            on_changed: on_layout_changed,
        };
        let is_first = !context.is_laid_out.get_value();
        mount(group, context);
        if is_first {
            // Des tailles en pixels se convertissent d'après la place que les panneaux occupent une fois étalés.
            context.changed();
        }
        memory
    });
    let own_id = auto_id(id);
    let style = move || {
        let direction = if orientation.get() == Orientation::Horizontal { "row" } else { "column" };
        let touch = context.touch_action();
        format!(
            "height:100%;width:100%;overflow:hidden;display:flex;flex-direction:{direction};flex-wrap:nowrap;touch-action:{touch}"
        )
    };
    view! {
        <Provider value=context>
            <div
                data-slot="resizable-panel-group"
                class=move || {
                    cn!(
                        "cn-resizable-panel-group flex h-full w-full aria-[orientation=vertical]:flex-col",
                        class.get().unwrap_or_default()
                    )
                }
                data-group="true"
                data-resizing=move || (dragged.get() || !settled.get()).then_some("true")
                data-testid=move || id.get()
                style=style
                id=move || own_id.get()
                {..slot.capture()}
                {..place.capture()}
            >
                {children()}
            </div>
        </Provider>
    }
}

/// Un panneau. Les classes vont au bloc intérieur, qui défile quand le contenu déborde.
#[component]
pub fn ResizablePanel(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] id: MaybeProp<String>,
    /// Taille de départ. Un nombre compte des pixels, `"50%"` une part du groupe.
    #[prop(into, optional)]
    default_size: Option<PanelSize>,
    #[prop(into, default = PanelSize::Percent(0.0))] min_size: PanelSize,
    #[prop(into, default = PanelSize::Percent(100.0))] max_size: PanelSize,
    /// Sous sa taille minimale, le panneau se replie.
    #[prop(optional)]
    collapsible: bool,
    #[prop(into, default = PanelSize::Percent(0.0))] collapsed_size: PanelSize,
    /// Distance à parcourir pour replier ou déplier. Par défaut, la moitié du chemin.
    #[prop(into, optional)]
    collapsed_threshold: Option<PanelSize>,
    /// Garde ses pixels quand le groupe change de taille, au lieu de sa part.
    #[prop(optional)]
    preserve_pixel_size: bool,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(into, optional)] on_resize: Option<Callback<PanelExtent>>,
    #[prop(optional)] handle: Option<PanelHandle>,
    children: Children,
) -> impl IntoView {
    let group = expect_context::<GroupContext>();
    let place = Slot::new();
    let own_id = auto_id(id);
    let disabled = Signal::derive(move || disabled.get().unwrap_or(false));
    let grow = RwSignal::new(None);
    Effect::new(move |_| {
        let (Some(el), Some(id)) = (place.get(), own_id.get()) else { return };
        if let Some(handle) = handle {
            handle.0.set(Some(id.clone()));
        }
        if group.is_laid_out.get_value() && grow.get_untracked().is_none() {
            // Un panneau ajouté part de rien et prend sa place au partage suivant.
            grow.set(Some(0.0));
        }
        let rules = Rules {
            min: min_size,
            max: max_size,
            default: default_size,
            collapsible,
            collapsed: collapsed_size,
            threshold: collapsed_threshold,
            fixed: preserve_pixel_size,
        };
        let panel = SendWrapper::new(Rc::new(Panel { id, el: el.clone(), rules, disabled, grow, on_resize }));
        group.panels.update_value(|panels| panels.push(panel));
        group.changed();
        cleanup(move || {
            group.panels.try_update_value(|panels| panels.retain(|panel| panel.el != el));
            group.changed();
        });
    });
    let outer = move || {
        let given = || {
            let id = id.get()?;
            group.default.with_value(|layout| layout.as_ref()?.get(&id).copied()).map(flex_grow)
        };
        let size = match (grow.get().or_else(given), default_size) {
            (Some(grow), _) => format!("flex-basis:0;flex-shrink:1;flex-grow:{grow}"),
            (None, Some(size)) => format!("flex-basis:{size}"),
            (None, None) => "flex-basis:0;flex-shrink:1;flex-grow:1".to_string(),
        };
        format!(
            "min-height:0;max-height:100%;height:auto;min-width:0;max-width:100%;width:auto;border:none;border-width:0;padding:0;margin:0;display:flex;overflow:visible;{size}"
        )
    };
    let inner = move || {
        let touch = group.touch_action();
        format!("max-height:100%;max-width:100%;flex-grow:1;overflow:auto;touch-action:{touch}")
    };
    view! {
        <div
            data-slot="resizable-panel"
            data-disabled=move || disabled.get().then_some("true")
            style=outer
            data-panel="true"
            data-testid=move || id.get()
            id=move || own_id.get()
            {..place.capture()}
        >
            <div class=move || class.get() style=inner>
                {children()}
            </div>
        </div>
    }
}

/// Séparation à tirer entre deux panneaux. Un double clic rend sa taille de départ au panneau voisin.
#[component]
pub fn ResizableHandle(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] id: MaybeProp<String>,
    /// Montre une poignée au milieu de la séparation.
    #[prop(optional)]
    with_handle: bool,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    /// Ignore le double clic.
    #[prop(optional)]
    disable_double_click: bool,
) -> impl IntoView {
    let group = expect_context::<GroupContext>();
    let place = Slot::new();
    let own_id = auto_id(id);
    let disabled = Signal::derive(move || disabled.get().unwrap_or(false));
    let announced = RwSignal::new(None::<(String, Announced)>);
    let drag = RwSignal::new(Drag::Inactive);
    let focused = RwSignal::new(false);
    Effect::new(move |_| {
        let (Some(el), Some(id)) = (place.get(), own_id.get()) else { return };
        let resets = !disable_double_click;
        let separator = Separator { id, el: el.clone(), disabled, resets, announced, drag };
        group.separators.update_value(|separators| separators.push(SendWrapper::new(Rc::new(separator))));
        group.changed();
        cleanup(move || {
            group.separators.try_update_value(|separators| separators.retain(|separator| separator.el != el));
            group.changed();
        });
    });
    let state = move || match (disabled.get(), drag.get(), focused.get()) {
        (true, ..) => "disabled",
        (_, Drag::Active, _) => "active",
        (_, _, true) => "focus",
        (_, Drag::Hover, _) => "hover",
        _ => "inactive",
    };
    let on_key = move |ev: KeyboardEvent| {
        if ev.default_prevented() || disabled.get_untracked() {
            return;
        }
        let Some(id) = own_id.get_untracked() else { return };
        let of = |group: Rc<Group>| {
            let separator = group.separators.iter().find(|separator| separator.id == id)?.clone();
            Some((group, separator))
        };
        if let Some((group, separator)) = groups().into_iter().find_map(of).filter(|(group, _)| !group.disabled) {
            on_key(&ev, &group, &separator);
        }
    };
    let number = move |of: fn(&Announced) -> f64| move || announced.get().map(|(_, at)| of(&at).to_string());
    let style = move || {
        let cursor = if disabled.get() && !group.disable_cursor.get() { "cursor:not-allowed;" } else { "" };
        format!("flex-basis:auto;{cursor}flex-grow:0;flex-shrink:0;touch-action:none")
    };
    let orientation = move || match group.orientation.get() {
        Orientation::Horizontal => "vertical",
        Orientation::Vertical => "horizontal",
    };
    view! {
        <div
            data-slot="resizable-handle"
            aria-controls=move || announced.get().map(|(panel, _)| panel)
            aria-disabled=move || disabled.get().then_some("true")
            aria-orientation=orientation
            aria-valuemax=number(|at| at.max)
            aria-valuemin=number(|at| at.min)
            aria-valuenow=number(|at| at.now)
            class=move || {
                cn!(
                    "cn-resizable-handle relative flex w-px items-center justify-center bg-border ring-offset-background after:absolute after:inset-y-0 after:left-1/2 after:w-1 after:-translate-x-1/2 focus-visible:ring-1 focus-visible:ring-ring focus-visible:outline-hidden aria-[orientation=horizontal]:h-px aria-[orientation=horizontal]:w-full aria-[orientation=horizontal]:after:left-0 aria-[orientation=horizontal]:after:h-1 aria-[orientation=horizontal]:after:w-full aria-[orientation=horizontal]:after:translate-x-0 aria-[orientation=horizontal]:after:-translate-y-1/2 [&[aria-orientation=horizontal]>div]:rotate-90",
                    class.get().unwrap_or_default()
                )
            }
            data-separator=state
            data-testid=move || id.get()
            id=move || own_id.get()
            on:blur=move |_| focused.set(false)
            on:focus=move |_| focused.set(true)
            on:keydown=on_key
            style=style
            tabindex=move || (!disabled.get()).then_some("0")
            role="separator"
            {..place.capture()}
        >
            {with_handle.then(|| view! { <div class="cn-resizable-handle-icon z-10 flex shrink-0"></div> })}
        </div>
    }
}
