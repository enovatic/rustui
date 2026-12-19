//! Tiroir : paliers de hauteur, empilement des tiroirs imbriqués et styles posés pendant un glissement.
//!
//! La lecture du geste lui-même est dans [`super::swipe`].

use super::dom::{Frame, Slot, cleanup, css, html, num, observe_size, prop, px, set_style, style_of};
use super::popup::{Change, Popup, Reason};
use super::swipe::{Drag, Pose};
use crate::behavior::{Controlled, Phase};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{self, HtmlElement};

const PROGRESS: &str = "--drawer-swipe-progress";
const HEIGHT: &str = "--drawer-height";
const FRONT_HEIGHT: &str = "--drawer-frontmost-height";
const MOVEMENT_X: &str = "--drawer-swipe-movement-x";
const MOVEMENT_Y: &str = "--drawer-swipe-movement-y";
const SNAP_OFFSET: &str = "--drawer-snap-point-offset";
const STRENGTH: &str = "--drawer-swipe-strength";
const DISMISSED: &str = "data-swipe-dismiss";
pub(super) const SWIPING: &str = "data-swiping";
pub(super) const ENDING: &str = "data-ending-style";

/// Sens du geste qui referme un tiroir. C'est aussi le bord de l'écran auquel il est attaché.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SwipeDirection {
    #[default]
    Down,
    Up,
    Left,
    Right,
}

impl SwipeDirection {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Down => "down",
            Self::Up => "up",
            Self::Left => "left",
            Self::Right => "right",
        }
    }

    pub const fn is_vertical(self) -> bool {
        matches!(self, Self::Down | Self::Up)
    }

    /// Distance parcourue dans ce sens ; négative quand le geste va à l'opposé.
    pub(crate) const fn along(self, (x, y): (f64, f64)) -> f64 {
        match self {
            Self::Down => y,
            Self::Up => -y,
            Self::Left => -x,
            Self::Right => x,
        }
    }
}

/// Hauteur à laquelle un tiroir peut s'arrêter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SnapPoint {
    /// Jusqu'à `1`, une part de la hauteur de l'écran ; au-delà, des pixels.
    Number(f64),
    Px(f64),
    Rem(f64),
}

impl From<f64> for SnapPoint {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

/// `"148px"` ou `"30rem"`. Toute autre écriture donne un palier ignoré.
impl From<&str> for SnapPoint {
    fn from(value: &str) -> Self {
        let value = value.trim();
        let number = |text: &str| text.trim_end().parse().unwrap_or(f64::NAN);
        if let Some(value) = value.strip_suffix("px") {
            Self::Px(number(value))
        } else if let Some(value) = value.strip_suffix("rem") {
            Self::Rem(number(value))
        } else {
            Self::Number(f64::NAN)
        }
    }
}

impl SnapPoint {
    fn height(self, viewport: f64, root_font: f64) -> Option<f64> {
        let height = match self {
            _ if viewport <= 0.0 => return None,
            Self::Number(part) if part <= 1.0 => part.clamp(0.0, 1.0) * viewport,
            Self::Number(px) | Self::Px(px) => px,
            Self::Rem(rem) => rem * root_font,
        };
        height.is_finite().then_some(height)
    }
}

/// Palier ramené aux dimensions de l'écran et du tiroir.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Stop {
    pub value: SnapPoint,
    pub height: f64,
    /// Distance dont le tiroir est repoussé vers son bord.
    pub offset: f64,
}

/// Les paliers qui tombent à la même hauteur, à un pixel près, n'en font qu'un : le dernier.
fn stops(points: &[SnapPoint], viewport: f64, popup: f64, root_font: f64) -> Vec<Stop> {
    let max = popup.min(viewport);
    if max <= 0.0 {
        return Vec::new();
    }
    let mut kept: Vec<Stop> = Vec::new();
    for value in points.iter().rev().copied() {
        let Some(height) = value.height(viewport, root_font).map(|h| h.clamp(0.0, max)) else { continue };
        if !kept.iter().any(|stop| (stop.height - height).abs() <= 1.0) {
            kept.push(Stop { value, height, offset: (popup - height).max(0.0) });
        }
    }
    kept.reverse();
    kept
}

/// Premier des paliers les plus proches, selon la mesure donnée.
pub(super) fn closest(stops: &[Stop], target: f64, of: impl Fn(&Stop) -> f64) -> Option<Stop> {
    let distance = |stop: &Stop| (of(stop) - target).abs();
    stops.iter().copied().reduce(|best, stop| if distance(&stop) < distance(&best) { stop } else { best })
}

/// Course qui sépare le palier le plus haut du suivant : l'arrière-plan s'éclaircit sur cette distance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Range {
    pub min: f64,
    pub span: f64,
}

fn range(stops: &[Stop]) -> Option<Range> {
    let mut offsets: Vec<f64> = stops.iter().map(|stop| stop.offset).collect();
    offsets.sort_by(f64::total_cmp);
    let (min, next, max) = (*offsets.first()?, *offsets.get(1)?, *offsets.last()?);
    let span = if next > min { next - min } else { max - min };
    (span > 0.0).then_some(Range { min, span })
}

impl Range {
    pub fn progress(self, offset: f64) -> f64 {
        ((offset - self.min) / self.span).clamp(0.0, 1.0)
    }
}

/// Réglages reçus du composant.
#[derive(Clone, Copy)]
pub(crate) struct Settings {
    pub direction: Signal<SwipeDirection>,
    pub points: Signal<Vec<SnapPoint>>,
    /// Un geste rapide n'avance que d'un palier.
    pub sequential: bool,
    pub active: Controlled<Option<SnapPoint>>,
    pub default: Option<SnapPoint>,
}

#[derive(Clone, Copy)]
pub(crate) struct Drawer {
    pub popup: Popup,
    pub backdrop: Slot,
    pub viewport: Slot,
    pub direction: Signal<SwipeDirection>,
    pub(super) settings: Settings,
    pub active: Signal<Option<SnapPoint>>,
    /// Tiroirs ouverts par-dessus celui-ci.
    pub above: Signal<usize>,
    parent: StoredValue<Option<Drawer>>,
    /// Ouvert depuis une autre fenêtre, qui porte déjà l'arrière-plan.
    nested: bool,

    pub(super) height: RwSignal<f64>,
    viewport_height: RwSignal<f64>,
    root_font: RwSignal<f64>,
    pub(super) stops: Memo<Vec<Stop>>,
    pub(super) range: Memo<Option<Range>>,
    pub(super) offset: Memo<Option<f64>>,

    /// Hauteur du tiroir qui se trouve au premier plan de la pile.
    front_height: RwSignal<f64>,
    child_in_front: StoredValue<bool>,
    has_child: RwSignal<bool>,
    pub child_swiping: RwSignal<bool>,
    child_progress: RwSignal<f64>,
    nested_swipe: StoredValue<bool>,

    pub(super) drag: StoredValue<Drag>,
    pub swiping: RwSignal<bool>,
    pub(super) pose: RwSignal<Pose>,
    pub(super) moved: RwSignal<(f64, f64)>,
    /// Le geste a refermé le tiroir : il garde son décalage pendant l'animation de sortie.
    pub(super) dismissed: RwSignal<bool>,
    /// Part de la durée de sortie à jouer, d'après la vitesse du geste.
    pub(super) strength: RwSignal<Option<f64>>,
    /// Palier à remettre si l'appelant refuse la fermeture.
    pub(super) abandoned: StoredValue<Option<Option<SnapPoint>>>,
    pub(super) refusal: Frame,
}

/// Ne réveille les effets que si la valeur change.
pub(super) fn put<T: PartialEq + Clone + Send + Sync + 'static>(signal: RwSignal<T>, value: T) {
    if signal.try_get_untracked().is_some_and(|before| before != value) {
        signal.set(value);
    }
}

fn pixels(value: f64) -> String {
    format!("{}px", num(value))
}

impl Drawer {
    pub fn new(popup: Popup, backdrop: Slot, nested: bool, above: Signal<usize>, settings: Settings) -> Self {
        let Settings { points, active, default, .. } = settings;
        let height = RwSignal::new(0.0);
        let viewport_height = RwSignal::new(0.0);
        let root_font = RwSignal::new(16.0);
        let active_point =
            Signal::derive(move || {
                let chosen = active.get();
                if active.is_controlled() {
                    return chosen;
                }
                points.with(|points| {
                    if points.is_empty() || chosen.is_some_and(|c| points.contains(&c)) { chosen } else { default }
                })
            });
        let resolved = Memo::new(move |_| {
            points.with(|points| stops(points, viewport_height.get(), height.get(), root_font.get()))
        });
        let offset = Memo::new(move |_| {
            let chosen = active_point.get()?;
            let stops = resolved.get();
            if let Some(stop) = stops.iter().find(|stop| stop.value == chosen) {
                return Some(stop.offset);
            }
            let wanted = chosen.height(viewport_height.get(), root_font.get())?;
            let wanted = wanted.clamp(0.0, height.get().min(viewport_height.get()).max(0.0));
            closest(&stops, wanted, |stop| stop.height).map(|stop| stop.offset)
        });
        let direction = settings.direction;
        let course = Memo::new(move |_| {
            let usable = points.with(|points| points.len() >= 2) && direction.get().is_vertical();
            if usable { resolved.with(|stops| range(stops)) } else { None }
        });
        let drawer = Self {
            popup,
            backdrop,
            viewport: Slot::new(),
            direction,
            settings,
            active: active_point,
            above,
            parent: StoredValue::new(use_context::<Drawer>()),
            nested,
            height,
            viewport_height,
            root_font,
            stops: resolved,
            range: course,
            offset,
            front_height: RwSignal::new(0.0),
            child_in_front: StoredValue::new(false),
            has_child: RwSignal::new(false),
            child_swiping: RwSignal::new(false),
            child_progress: RwSignal::new(0.0),
            nested_swipe: StoredValue::new(false),
            drag: StoredValue::new(Drag::default()),
            swiping: RwSignal::new(false),
            pose: RwSignal::new(Pose::default()),
            moved: RwSignal::new((0.0, 0.0)),
            dismissed: RwSignal::new(false),
            strength: RwSignal::new(None),
            abandoned: StoredValue::new(None),
            refusal: Frame::new(),
        };
        // Un tiroir refermé se rouvrira à son palier de départ.
        popup.on_change(move |open, change| {
            if !open && !change.pending_only && drawer.has_points() {
                active.set(default);
            }
        });
        drawer
    }

    pub fn has_points(self) -> bool {
        self.settings.points.with_untracked(|points| !points.is_empty())
    }

    pub(super) fn parent(self) -> Option<Drawer> {
        self.parent.try_get_value().flatten()
    }

    pub fn is_expanded(self) -> bool {
        self.active.get() == Some(SnapPoint::Number(1.0))
    }

    // -------------------------------------------------------------- effets

    /// À appeler dans la portée qui construit la surface : tout s'arrête quand elle quitte la page.
    pub fn follow_surface(self) {
        self.measure_viewport();
        self.measure_surface();
        self.style_surface();
        self.report_to_parent();
        self.follow_gestures();
        let Self { popup, range, swiping, offset, .. } = self;
        Effect::new(move |_| {
            let Some(range) = range.get() else { return };
            if swiping.get() {
                return;
            }
            self.front_height.track();
            let hidden = !popup.open.get() || self.nested;
            let progress = offset.get().filter(|_| !hidden).map_or(0.0, |offset| range.progress(offset));
            self.show_progress(progress);
        });
        Effect::new(move |_| {
            if popup.open.get() {
                self.reset();
                self.clear_release();
            }
        });
        on_cleanup(move || {
            if let Some(backdrop) = self.backdrop.peek() {
                let _ = backdrop.remove_attribute(SWIPING);
            }
            self.finish_nested_swipe();
        });
    }

    fn measure_viewport(self) {
        Effect::new(move |_| {
            let Some(viewport) = self.viewport.get() else { return };
            let watched = viewport.clone();
            let measure = move || {
                put(self.viewport_height, f64::from(watched.offset_height()));
                put(self.root_font, px(&css(&style_of(&html()), "font-size")));
            };
            measure();
            observe_size(&viewport, measure);
        });
    }

    fn measure_surface(self) {
        let last = StoredValue::new(0.0);
        let measure = move || {
            let Some(surface) = self.popup.surface.peek() else { return };
            let (before, now) = (last.get_value(), f64::from(surface.offset_height()));
            // Étiré par la pile : sa propre hauteur n'est pas lisible.
            if before > 0.0 && self.front_height.get_untracked() > before && now > before {
                return;
            }
            if before > 0.0 && self.has_child.get_untracked() {
                self.take_height(before);
            } else if now != before {
                last.set_value(now);
                self.take_height(now);
            }
        };
        Effect::new(move |_| {
            let Some(surface) = self.popup.surface.get() else { return };
            let _ = self.above.get() > 0;
            stop_inheritance();
            measure();
            observe_size(&surface, measure);
        });
    }

    fn take_height(self, height: f64) {
        put(self.height, height);
        if !self.child_in_front.get_value() && height > 0.0 {
            put(self.front_height, height);
        }
    }

    fn style_surface(self) {
        let Self { popup, height, above, strength, .. } = self;
        Effect::new(move |_| {
            let Some(surface) = popup.surface.get() else { return };
            let height = height.get();
            let fixed = self.has_child.get() || popup.phase.get() == Some(Phase::Ending);
            let front = self.front_height.get();
            let strength = strength.get().filter(|s| s.is_finite() && *s > 0.0).unwrap_or(1.0);
            let pushed = self.settled_offset().unwrap_or(0.0);
            let pushed = if self.direction.get() == SwipeDirection::Up { -pushed } else { pushed };
            set_style(&surface, "--nested-drawers", Some(&above.get().to_string()));
            set_style(&surface, HEIGHT, (height > 0.0 && fixed).then(|| pixels(height)).as_deref());
            set_style(&surface, SNAP_OFFSET, Some(&pixels(pushed)));
            set_style(&surface, FRONT_HEIGHT, (front > 0.0).then(|| pixels(front)).as_deref());
            set_style(&surface, STRENGTH, Some(&num(strength)));
        });
        Effect::new(move |_| {
            if let Some(surface) = popup.surface.get() {
                self.style_drag(&surface);
            }
        });
        Effect::new(move |_| {
            if let Some(surface) = popup.surface.get() {
                set_style(&surface, PROGRESS, Some(&num(self.child_progress.get().max(0.0))));
            }
        });
    }

    /// Décalage du palier atteint, pour un tiroir du haut ou du bas.
    fn settled_offset(self) -> Option<f64> {
        let usable = self.settings.points.with(|points| !points.is_empty()) && self.direction.get().is_vertical();
        self.offset.get().filter(|_| usable)
    }

    fn style_drag(self, surface: &HtmlElement) {
        let (pose, (x, y), swiping) = (self.pose.get(), self.moved.get(), self.swiping.get());
        let resting = !swiping && (x, y) == (pose.x, pose.y) && !self.dismissed.get();
        let (moved_x, mut moved_y) = if resting { (0.0, 0.0) } else { (x - pose.x, y - pose.y) };
        let mut transform =
            swiping.then(|| format!("translateX({}px) translateY({}px) scale({})", num(x), num(y), num(pose.scale)));
        let has_points = self.settings.points.with(|points| !points.is_empty());
        if has_points && self.direction.get() == SwipeDirection::Down {
            transform = None;
            let base = self.settled_offset().unwrap_or(0.0);
            // Au-delà du palier le plus haut, le tiroir résiste.
            if swiping && base + moved_y < 0.0 {
                moved_y = -(base + moved_y).abs().sqrt() - base;
            }
        }
        set_style(surface, "transition", swiping.then_some("none"));
        set_style(surface, "transform", transform.as_deref());
        set_style(surface, MOVEMENT_X, Some(&pixels(moved_x)));
        set_style(surface, MOVEMENT_Y, Some(&pixels(moved_y)));
    }

    // -------------------------------------------------------------- pile de tiroirs

    fn report_to_parent(self) {
        let Some(parent) = self.parent() else { return };
        let popup = self.popup;
        Effect::new(move |_| {
            if popup.open.get() {
                parent.child_height(self.front_height.get());
                cleanup(move || parent.child_height(0.0));
            }
        });
        Effect::new(move |_| {
            put(parent.has_child, popup.open.get() || popup.phase.get() == Some(Phase::Ending));
        });
        Effect::new(move |_| {
            if !popup.open.get() {
                parent.child_progress(0.0);
            }
        });
        on_cleanup(move || {
            put(parent.has_child, false);
            parent.child_progress(0.0);
        });
    }

    fn child_height(self, height: f64) {
        if self.child_in_front.try_set_value(height > 0.0).is_some() {
            return;
        }
        let own = self.height.try_get_untracked().unwrap_or(0.0);
        let front = if height > 0.0 { height } else { own };
        if front > 0.0 {
            put(self.front_height, front);
        }
    }

    fn child_progress(self, progress: f64) {
        put(self.child_progress, if progress.is_finite() { progress } else { 0.0 });
        if let Some(parent) = self.parent() {
            parent.child_progress(progress);
        }
    }

    fn child_swiping(self, swiping: bool) {
        put(self.child_swiping, swiping);
        if let Some(parent) = self.parent() {
            parent.child_swiping(swiping);
        }
    }

    pub(super) fn start_nested_swipe(self) {
        if let Some(parent) = self.parent().filter(|_| !self.nested_swipe.get_value()) {
            self.nested_swipe.set_value(true);
            parent.child_swiping(true);
        }
    }

    pub(super) fn finish_nested_swipe(self) {
        if self.nested_swipe.try_get_value() == Some(true) {
            self.nested_swipe.set_value(false);
            if let Some(parent) = self.parent() {
                parent.child_swiping(false);
            }
        }
    }

    // -------------------------------------------------------------- progression et fermeture

    /// Reporte l'avancement du geste sur l'arrière-plan, ou sur les tiroirs du dessous.
    pub(super) fn show_gesture(self, progress: f64) {
        if let Some(parent) = self.parent() {
            let progress = if self.popup.is_open() { progress } else { 0.0 };
            parent.child_progress(progress);
            if progress <= 0.0 {
                self.finish_nested_swipe();
            }
        }
        self.show_progress(progress);
    }

    fn show_progress(self, progress: f64) {
        let Some(backdrop) = self.backdrop.peek() else { return };
        let shown = self.popup.is_open() && !self.nested && progress > 0.0;
        let front = self.front_height.get_untracked();
        set_style(&backdrop, PROGRESS, Some(&num(if shown { progress } else { 0.0 })));
        set_style(&backdrop, HEIGHT, (shown && front > 0.0).then(|| pixels(front)).as_deref());
    }

    pub(super) fn mark_dismissed(self, on: bool) {
        for el in [self.popup.surface.peek(), self.backdrop.peek()].into_iter().flatten() {
            let _ = if on { el.set_attribute(DISMISSED, "") } else { el.remove_attribute(DISMISSED) };
        }
    }

    pub(super) fn clear_release(self) {
        self.mark_dismissed(false);
        if let Some(surface) = self.popup.surface.peek() {
            let _ = surface.remove_attribute(ENDING);
        }
        put(self.strength, None);
    }

    /// Le geste demande la fermeture. Un appelant qui tient l'état peut la refuser : le tiroir reprend alors sa place.
    pub(super) fn dismiss(self, ev: &web_sys::Event) {
        if let Some(backdrop) = self.backdrop.peek() {
            set_style(&backdrop, PROGRESS, Some("0"));
            set_style(&backdrop, HEIGHT, None);
        }
        self.popup.set(false, Change::from(Reason::Swipe, ev));
        if !self.popup.is_open() {
            self.abandoned.set_value(None);
            self.mark_dismissed(true);
            return;
        }
        self.refusal.request(move || {
            let before = self.abandoned.try_update_value(Option::take).flatten();
            if self.popup.is_open() {
                if let Some(point) = before {
                    self.settings.active.set(point);
                }
                self.clear_release();
                self.reset();
            }
        });
    }
}

/// Ces variables changent à chaque image : sans héritage, le navigateur ne recalcule pas tout le contenu du tiroir.
fn stop_inheritance() {
    thread_local!(static DONE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
    if DONE.replace(true) {
        return;
    }
    let css = prop(&window(), "CSS");
    let Ok(register) = prop(&css, "registerProperty").dyn_into::<js_sys::Function>() else { return };
    let lengths = [MOVEMENT_X, MOVEMENT_Y, SNAP_OFFSET].map(|name| (name, "<length>", "0px"));
    for (name, syntax, initial) in lengths.into_iter().chain([(PROGRESS, "<number>", "0"), (STRENGTH, "<number>", "1")])
    {
        let options = js_sys::Object::new();
        let set = |key: &str, value: &leptos::wasm_bindgen::JsValue| js_sys::Reflect::set(&options, &key.into(), value);
        let _ = set("name", &name.into());
        let _ = set("syntax", &syntax.into());
        let _ = set("inherits", &false.into());
        let _ = set("initialValue", &initial.into());
        // Échoue sans conséquence si la page les a déjà déclarées.
        let _ = register.call1(&css, &options);
    }
}

/// Geste « retour » d'Android : il referme le tiroir au lieu de quitter la page.
pub(crate) fn close_on_back(popup: Popup, topmost: Signal<bool>) {
    Effect::new(move |_| {
        if !popup.open.get() || !topmost.get() {
            return;
        }
        if !window().navigator().user_agent().is_ok_and(|agent| agent.to_lowercase().contains("android")) {
            return;
        }
        let Ok(constructor) = prop(&window(), "CloseWatcher").dyn_into::<js_sys::Function>() else { return };
        let Ok(watcher) = js_sys::Reflect::construct(&constructor, &js_sys::Array::new()) else { return };
        let Ok(target) = watcher.clone().dyn_into::<web_sys::EventTarget>() else { return };
        let listener = super::dom::listen::<web_sys::Event>(&target, "close", false, move |ev| {
            if popup.is_open() {
                popup.set(false, Change::from(Reason::Close, &ev));
            }
        });
        cleanup(move || {
            drop(listener);
            if let Ok(destroy) = prop(&watcher, "destroy").dyn_into::<js_sys::Function>() {
                let _ = destroy.call0(&watcher);
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    const FONT: f64 = 16.0;

    #[test]
    fn heights_follow_the_unit() {
        let height = |point: SnapPoint| point.height(1000.0, FONT);
        assert_eq!(height(0.5.into()), Some(500.0));
        assert_eq!(height(1.0.into()), Some(1000.0));
        assert_eq!(height(320.0.into()), Some(320.0));
        assert_eq!(height("148px".into()), Some(148.0));
        assert_eq!(height(" 30rem ".into()), Some(480.0));
        assert_eq!(height("50%".into()), None);
    }

    #[test]
    fn stops_are_bounded_and_merged() {
        let points = [SnapPoint::Px(200.0), SnapPoint::Px(200.5), SnapPoint::Number(1.0)];
        let found = stops(&points, 1000.0, 800.0, FONT);
        assert_eq!(found.iter().map(|s| (s.height, s.offset)).collect::<Vec<_>>(), [(200.5, 599.5), (800.0, 0.0)]);
        assert_eq!(found[0].value, SnapPoint::Px(200.5));
        assert!(stops(&points, 1000.0, 0.0, FONT).is_empty());
    }

    #[test]
    fn progress_runs_between_the_two_highest_stops() {
        let points = [SnapPoint::Px(100.0), SnapPoint::Px(400.0), SnapPoint::Px(800.0)];
        let range = range(&stops(&points, 1000.0, 800.0, FONT)).expect("trois paliers");
        assert_eq!((range.min, range.span), (0.0, 400.0));
        assert_eq!(range.progress(200.0), 0.5);
        assert_eq!(range.progress(700.0), 1.0);
    }
}
