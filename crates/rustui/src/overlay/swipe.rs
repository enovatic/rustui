//! Glissement qui referme un tiroir ou le déplace d'un palier à l'autre, à la souris, au stylet ou au doigt.

use super::dom::{active_element, body, contains, css, hold, html, listen, listen_touch, prop, style_of, target_of};
use super::drawer::{Drawer, ENDING, SWIPING, SnapPoint, SwipeDirection, closest, put};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{self, Element, Event, HtmlElement, HtmlInputElement, PointerEvent, Touch, TouchEvent};

type Point = (f64, f64);

/// Éléments qui gardent la souris pour eux.
const INTERACTIVE: &str = "button,a,input,select,textarea,label,[role=\"button\"]";
const IGNORED: &str = "[data-base-ui-swipe-ignore]";
/// Contenu du tiroir : la souris y sélectionne du texte, seul le doigt y fait glisser le tiroir.
const CONTENT: &str = "[data-drawer-content]";

/// Distance à partir de laquelle un geste compte, en pixels.
const MIN_DISTANCE: f64 = 10.0;
/// Recul après lequel un geste est considéré comme abandonné, en pixels.
const CHANGE_OF_MIND: f64 = 10.0;
/// Vitesse au-delà de laquelle un geste referme le tiroir quelle que soit la distance, en pixels par milliseconde.
const FAST: f64 = 0.5;

/// Transformation appliquée au tiroir au début du geste.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Pose {
    pub x: f64,
    pub y: f64,
    pub scale: f64,
}

impl Default for Pose {
    fn default() -> Self {
        Self { x: 0.0, y: 0.0, scale: 1.0 }
    }
}

impl Pose {
    pub(crate) fn of(el: &Element) -> Self {
        let transform = css(&style_of(el), "transform");
        let inner = transform.split_once('(').and_then(|(_, rest)| rest.strip_suffix(')')).unwrap_or_default();
        let values: Vec<f64> = inner.split(", ").filter_map(|value| value.parse().ok()).collect();
        match values.len() {
            6 => Self { x: values[4], y: values[5], scale: values[0].hypot(values[1]) },
            16 => Self { x: values[12], y: values[13], scale: values[0] },
            _ => Self::default(),
        }
    }
}

/// Déplacement depuis le début du geste.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Travel {
    delta: Point,
    direction: Option<SwipeDirection>,
}

/// Geste en cours. `Default` est l'état de repos.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Drag {
    active: bool,
    start: Point,
    offset: Point,
    last: Option<Point>,
    pose: Pose,
    direction: Option<SwipeDirection>,
    furthest: f64,
    cancelled: bool,
    /// Point d'où mesurer un retour en arrière.
    baseline: Point,
    first_move: bool,
    /// Appui qui n'est pas encore un geste : le pointeur peut entrer dans le tiroir plus tard.
    pending: Option<Point>,
    from_scrollable: bool,
    button_seen: bool,
    size: Point,
    progress: f64,
    threshold: f64,
    started_at: Option<f64>,
    sample: Option<(Point, f64)>,
    velocity: Point,
    travel: Option<Travel>,
    touch: Touching,
}

/// Doigt posé sur le tiroir, qui peut aussi vouloir en faire défiler le contenu.
#[derive(Clone, Copy, Debug, Default)]
struct Touching {
    ignored: bool,
    tracked: bool,
    start: Point,
    last: Point,
    scrolls: bool,
    scrolls_across: bool,
    /// `None` tant que rien n'est décidé.
    allowed: Option<bool>,
    native_scroll: bool,
}

/// Évènement de la souris ou du doigt. `pointer` est absent pour le doigt.
struct Gesture<'a> {
    event: &'a Event,
    pointer: Option<&'a PointerEvent>,
    at: Option<Point>,
}

impl<'a> Gesture<'a> {
    fn mouse(ev: &'a PointerEvent) -> Self {
        let at = (f64::from(ev.client_x()), f64::from(ev.client_y()));
        Self { event: ev, pointer: Some(ev), at: Some(at) }
    }

    fn finger(ev: &'a TouchEvent) -> Self {
        Self { event: ev, pointer: None, at: ev.touches().get(0).as_ref().map(point_of) }
    }

    fn is_touch(&self) -> bool {
        self.pointer.is_none()
    }

    fn time(&self) -> Option<f64> {
        Some(self.event.time_stamp()).filter(|time| *time > 0.0)
    }
}

struct Release {
    delta: Point,
    average: Point,
    last: Point,
}

fn point_of(touch: &Touch) -> Point {
    (f64::from(touch.client_x()), f64::from(touch.client_y()))
}

fn at_point((x, y): Point) -> Option<Element> {
    document().element_from_point(x as f32, y as f32)
}

fn within(el: Option<&Element>, selector: &str) -> bool {
    el.is_some_and(|el| el.closest(selector).ok().flatten().is_some())
}

// ------------------------------------------------------------------ défilement

fn overflow(el: &Element, vertical: bool) -> i32 {
    if vertical { el.scroll_height() - el.client_height() } else { el.scroll_width() - el.client_width() }
}

fn is_scrollable(el: &Element, vertical: bool) -> bool {
    let property = if vertical { "overflow-y" } else { "overflow-x" };
    matches!(css(&style_of(el), property).as_str(), "auto" | "scroll") && overflow(el, vertical) > 0
}

/// Élément qui défile sous le doigt, jusqu'à `root` compris.
fn scrollable_under(target: Option<&Element>, root: &Element, vertical: bool) -> Option<Element> {
    let mut node = target.filter(|el| el.is_instance_of::<HtmlElement>()).cloned();
    while let Some(el) = node.filter(|el| el != root) {
        if is_scrollable(&el, vertical) {
            return Some(el);
        }
        node = el.parent_element();
    }
    is_scrollable(root, vertical).then(|| root.clone())
}

fn has_scrollable_ancestor(target: &Element, root: &Element, vertical: bool) -> bool {
    let mut node = Some(target.clone());
    while let Some(el) = node.filter(|el| el != root) {
        if is_scrollable(&el, vertical) {
            return true;
        }
        node = el.parent_element();
    }
    false
}

/// Le contenu est-il défilé jusqu'au bord d'où part le geste de fermeture ?
fn at_edge(el: &Element, direction: SwipeDirection) -> bool {
    let vertical = direction.is_vertical();
    let position = prop(el, if vertical { "scrollTop" } else { "scrollLeft" }).as_f64().unwrap_or(0.0);
    match direction {
        SwipeDirection::Down | SwipeDirection::Right => position <= 0.0,
        SwipeDirection::Up | SwipeDirection::Left => position >= f64::from(overflow(el, vertical).max(0)),
    }
}

// ------------------------------------------------------------------ sélection de texte

fn selection() -> Option<web_sys::Selection> {
    document().get_selection().ok().flatten().filter(|selection| !selection.is_collapsed())
}

/// Le doigt ajuste une sélection de texte : il ne déplace pas le tiroir.
fn selects_text(root: &HtmlElement) -> bool {
    if let Some(field) = active_element().filter(|el| root.contains(Some(el)))
        && matches!(field.tag_name().as_str(), "INPUT" | "TEXTAREA")
        && let (Some(start), Some(end)) =
            (prop(&field, "selectionStart").as_f64(), prop(&field, "selectionEnd").as_f64())
        && start < end
    {
        return true;
    }
    selection().is_some_and(|selection| {
        selection.contains_node_with_allow_partial_containment(root, true).unwrap_or(false) || touches(&selection, root)
    })
}

fn touches(selection: &web_sys::Selection, root: &HtmlElement) -> bool {
    let root = Some(root);
    contains(root, selection.anchor_node().as_ref()) || contains(root, selection.focus_node().as_ref())
}

fn on_range_input(ev: &Event) -> bool {
    let path = ev.composed_path();
    path.iter().any(|el| el.dyn_ref::<HtmlInputElement>().is_some_and(|input| input.type_() == "range"))
}

// ------------------------------------------------------------------ reconnaissance du geste

impl Drawer {
    /// Écoute la zone autour du tiroir tant qu'elle est dans la page.
    pub(super) fn follow_gestures(self) {
        Effect::new(move |_| {
            let Some(viewport) = self.viewport.get() else { return };
            let pen = StoredValue::new(String::new());
            hold(listen::<PointerEvent>(&viewport, "pointerdown", false, move |ev| {
                pen.set_value(ev.pointer_type());
                let under = at_point((f64::from(ev.client_x()), f64::from(ev.client_y())));
                let taken = within(under.as_ref(), IGNORED) || within(under.as_ref(), CONTENT);
                if self.accepts_gestures() && !taken && ev.pointer_type() != "touch" {
                    self.press(&Gesture::mouse(&ev));
                }
            }));
            hold(listen::<PointerEvent>(&viewport, "pointermove", false, move |ev| {
                if self.accepts_drag() && ev.pointer_type() != "touch" {
                    self.slide(&Gesture::mouse(&ev));
                }
            }));
            for name in ["pointerup", "pointercancel"] {
                hold(listen::<PointerEvent>(&viewport, name, false, move |ev| {
                    if pen.get_value() == ev.pointer_type() {
                        pen.set_value(String::new());
                    }
                    if self.accepts_drag() && ev.pointer_type() != "touch" {
                        self.let_go(&Gesture::mouse(&ev));
                    }
                }));
            }
            hold(listen_touch(&viewport, "touchstart", true, move |ev| {
                // Un stylet envoie les deux familles d'évènements : le pointeur suffit.
                let from_pen = pen.get_value() == "pen";
                if from_pen {
                    pen.set_value(String::new());
                }
                self.touch_start(&ev, from_pen);
            }));
            hold(listen_touch(&viewport, "touchmove", true, move |ev| {
                let touch = self.drag.with_value(|drag| drag.touch);
                let undecided = touch.scrolls && touch.allowed != Some(true);
                let native = touch.tracked && (touch.native_scroll || touch.allowed == Some(false) || undecided);
                if !touch.ignored && !native && !on_range_input(&ev) && self.accepts_drag() {
                    self.slide(&Gesture::finger(&ev));
                }
            }));
            for name in ["touchend", "touchcancel"] {
                hold(listen_touch(&viewport, name, true, move |ev| {
                    self.drag.update_value(|drag| drag.touch = Touching::default());
                    pen.set_value(String::new());
                    if self.accepts_drag() {
                        self.let_go(&Gesture::finger(&ev));
                    }
                }));
            }
            let root = viewport.clone();
            hold(listen_touch(&document(), "touchmove", false, move |ev| self.hold_page(&ev, &root)));
        });
    }

    fn accepts_drag(self) -> bool {
        self.popup.mounted.get_untracked() && self.above.get_untracked() == 0
    }

    fn accepts_gestures(self) -> bool {
        self.popup.is_open() && self.accepts_drag()
    }

    /// Un tiroir à paliers se déplace dans les deux sens.
    fn goes_both_ways(self) -> bool {
        self.has_points() && self.direction.get_untracked().is_vertical()
    }

    fn allows(self, direction: SwipeDirection) -> bool {
        let own = self.direction.get_untracked();
        direction == own || (self.goes_both_ways() && direction.is_vertical())
    }

    /// Sens du geste quand il n'y en a qu'un de possible.
    fn only_direction(self) -> Option<SwipeDirection> {
        (!self.goes_both_ways()).then(|| self.direction.get_untracked())
    }

    fn set_swiping(self, on: bool) {
        if self.drag.with_value(|drag| drag.active) == on {
            return;
        }
        self.drag.update_value(|drag| drag.active = on);
        put(self.swiping, on);
        if let Some(backdrop) = self.backdrop.peek() {
            let _ = if on { backdrop.set_attribute(SWIPING, "") } else { backdrop.remove_attribute(SWIPING) };
        }
    }

    pub(super) fn reset(self) {
        self.set_swiping(false);
        put(self.dismissed, false);
        put(self.moved, (0.0, 0.0));
        put(self.pose, Pose::default());
        self.advance(0.0, None);
        self.drag.update_value(|drag| *drag = Drag { touch: drag.touch, ..Drag::default() });
    }

    fn can_start(self, at: Point, gesture: &Gesture) -> bool {
        let Some(surface) = self.popup.surface.peek() else { return false };
        let under = at_point(at);
        let inside = contains(Some(&surface), under.as_deref());
        if !inside || (gesture.is_touch() && selects_text(&surface)) {
            return false;
        }
        !(gesture.event.type_() == "touchstart" && within(under.as_ref(), IGNORED))
    }

    fn press(self, gesture: &Gesture) {
        let button = gesture.pointer.map_or(0, |ev| ev.button());
        let Some(at) = gesture.at.filter(|_| !gesture.event.default_prevented() && button == 0) else { return };
        self.drag.update_value(|drag| {
            drag.pending = Some(at);
            drag.from_scrollable = false;
            drag.button_seen = false;
        });
        if self.can_start(at, gesture) && self.start(at, gesture, false) {
            self.drag.update_value(|drag| drag.pending = None);
        }
    }

    /// `from_edge` : le contenu défile, mais il est arrivé au bord et le geste prend la suite.
    fn start(self, at: Point, gesture: &Gesture, from_edge: bool) -> bool {
        let vertical = self.direction.get_untracked().is_vertical();
        let target = at_point(at).or_else(|| target_of(gesture.event));
        let scrolls = gesture.is_touch() && scrollable_under(target.as_ref(), &body(), vertical).is_some();
        self.drag.update_value(|drag| drag.from_scrollable = scrolls && from_edge);
        if (scrolls && !from_edge) || (!gesture.is_touch() && within(target.as_ref(), INTERACTIVE)) {
            return false;
        }
        let Some(surface) = self.popup.surface.peek() else { return false };
        if !from_edge && target.is_some_and(|target| has_scrollable_ancestor(&target, &surface, vertical)) {
            return false;
        }
        let size = (f64::from(surface.offset_width()), f64::from(surface.offset_height()));
        let pose = Pose::of(&surface);
        self.drag.update_value(|drag| {
            drag.cancelled = false;
            drag.direction = None;
            drag.furthest = 0.0;
            drag.start = at;
            drag.baseline = at;
            drag.last = Some(at);
            drag.started_at = gesture.time();
            drag.size = size;
            if let Some(direction) = self.only_direction() {
                drag.threshold = threshold(size, direction);
            }
            drag.pose = pose;
            drag.offset = (pose.x, pose.y);
            drag.record(gesture.time());
        });
        put(self.pose, pose);
        put(self.moved, (pose.x, pose.y));
        if let Some(ev) = gesture.pointer {
            let _ = surface.set_pointer_capture(ev.pointer_id());
            if let Some(selection) = selection().filter(|selection| touches(selection, &surface)) {
                let _ = selection.remove_all_ranges();
            }
        }
        self.set_swiping(true);
        self.drag.update_value(|drag| drag.first_move = true);
        self.advance(0.0, None);
        true
    }

    fn slide(self, gesture: &Gesture) {
        let Some(at) = gesture.at else { return };
        if let Some(ev) = gesture.pointer {
            let primary = ev.buttons() % 2 == 1;
            if primary {
                self.drag.update_value(|drag| drag.button_seen = true);
            }
            // Un autre bouton a pris la main, ou le relâchement a eu lieu hors de la page.
            let lost = ev.buttons() == 0 && self.drag.with_value(|drag| drag.button_seen);
            if (ev.buttons() != 0 && !primary) || lost {
                self.cancel(ev);
                return;
            }
        }
        let Drag { active, pending, .. } = self.drag.get_value();
        if let Some(pressed) = pending.filter(|_| !active) {
            if !gesture.is_touch() && gesture.event.default_prevented() {
                self.forget_press();
                return;
            }
            if self.can_start(at, gesture) {
                let from_edge = match self.leaves_scroll(gesture, pressed, at) {
                    Some(false) => return,
                    leaves => leaves == Some(true),
                };
                if self.start(at, gesture, from_edge) {
                    self.drag.update_value(|drag| {
                        drag.pending = None;
                        if from_edge {
                            // La distance parcourue avant le bord compte : un geste bref suffit à refermer.
                            drag.start = pressed;
                            drag.baseline = pressed;
                            drag.last = Some(pressed);
                            drag.first_move = false;
                        } else {
                            drag.from_scrollable = false;
                        }
                    });
                }
            }
        }
        let last = self.drag.with_value(|drag| drag.last).unwrap_or(at);
        self.drag.update_value(|drag| drag.last = Some(at));
        self.follow(gesture, at, (at.0 - last.0, at.1 - last.1));
    }

    /// Le geste part-il du bord d'un contenu qui défile ? `None` quand la question ne se pose pas.
    fn leaves_scroll(self, gesture: &Gesture, from: Point, at: Point) -> Option<bool> {
        let surface = self.popup.surface.peek().filter(|_| gesture.is_touch())?;
        let vertical = self.direction.get_untracked().is_vertical();
        let target = at_point(at).or_else(|| target_of(gesture.event));
        let scrolled = scrollable_under(target.as_ref(), &body(), vertical)?;
        if !surface.contains(Some(&scrolled)) && !scrolled.contains(Some(&surface)) {
            return None;
        }
        let moved = if vertical { at.1 - from.1 } else { at.0 - from.0 };
        let towards = match (vertical, moved) {
            (_, 0.0) => return None,
            (true, moved) if moved > 0.0 => SwipeDirection::Down,
            (true, _) => SwipeDirection::Up,
            (false, moved) if moved > 0.0 => SwipeDirection::Right,
            (false, _) => SwipeDirection::Left,
        };
        Some(self.allows(towards) && at_edge(&scrolled, towards))
    }

    fn follow(self, gesture: &Gesture, at: Point, movement: Point) {
        let vertical = self.direction.get_untracked().is_vertical();
        let mut drag = self.drag.get_value();
        if !drag.active {
            return;
        }
        if gesture.is_touch() && !drag.from_scrollable {
            let boundary = gesture.event.current_target().and_then(|el| el.dyn_into::<Element>().ok());
            let target = target_of(gesture.event);
            if boundary.is_some_and(|root| scrollable_under(target.as_ref(), &root, vertical).is_some()) {
                return;
            }
        }
        if gesture.pointer.is_some() {
            gesture.event.prevent_default();
        }
        if drag.first_move {
            drag.start = at;
            drag.started_at = gesture.time().or(drag.started_at);
            drag.first_move = false;
        }
        let turned = |moved: f64, at: f64, from: f64| (moved < 0.0 && at > from) || (moved > 0.0 && at < from);
        if turned(movement.1, at.1, drag.baseline.1) {
            drag.baseline.1 = at.1;
        }
        if turned(movement.0, at.0, drag.baseline.0) {
            drag.baseline.0 = at.0;
        }
        let delta = (at.0 - drag.start.0, at.1 - drag.start.1);
        if let Some(direction) = drag.direction {
            let displaced = direction.along((at.0 - drag.baseline.0, at.1 - drag.baseline.1));
            if displaced > drag.threshold {
                drag.cancelled = false;
            } else if !self.goes_both_ways() && drag.furthest - displaced >= CHANGE_OF_MIND {
                drag.cancelled = true;
            }
        } else {
            let candidate = if delta.0.abs() >= delta.1.abs() {
                if delta.0 > 0.0 { SwipeDirection::Right } else { SwipeDirection::Left }
            } else if delta.1 > 0.0 {
                SwipeDirection::Down
            } else {
                SwipeDirection::Up
            };
            if self.allows(candidate) {
                drag.direction = Some(candidate);
                drag.furthest = candidate.along(delta);
                if let Some(surface) = self.popup.surface.peek() {
                    let size = (f64::from(surface.offset_width()), f64::from(surface.offset_height()));
                    drag.threshold = threshold(size, candidate);
                }
            }
        }
        // Tiré à l'opposé de son bord, le tiroir résiste.
        let resisted = |delta: f64, allowed: bool| if allowed { delta } else { delta.signum() * delta.abs().sqrt() };
        drag.offset = (drag.pose.x, drag.pose.y);
        if vertical {
            let towards = if delta.1 < 0.0 { SwipeDirection::Up } else { SwipeDirection::Down };
            drag.offset.1 += resisted(delta.1, delta.1 == 0.0 || self.allows(towards));
        } else {
            let towards = if delta.0 < 0.0 { SwipeDirection::Left } else { SwipeDirection::Right };
            drag.offset.0 += resisted(delta.0, delta.0 == 0.0 || self.allows(towards));
        }
        drag.record(gesture.time());
        self.drag.set_value(drag);
        put(self.moved, drag.offset);
        let travel = Travel { delta: drag.delta(), direction: drag.direction };
        let size = if vertical { drag.size.1 } else { drag.size.0 };
        let progress = match self.only_direction().or(drag.direction) {
            Some(direction) if size > 0.0 && drag.pose.scale >= 0.0 => {
                let scale = if drag.pose.scale == 0.0 { 1.0 } else { drag.pose.scale };
                direction.along(travel.delta).max(0.0) / (size * scale)
            }
            _ => 0.0,
        };
        self.advance(progress, Some(travel));
    }

    fn forget_press(self) {
        self.drag.update_value(|drag| {
            drag.pending = None;
            drag.from_scrollable = false;
            drag.last = None;
        });
    }

    fn cancel(self, ev: &PointerEvent) {
        self.forget_press();
        if !self.drag.with_value(|drag| drag.active) {
            return;
        }
        self.set_swiping(false);
        self.return_to_pose();
        self.drag.update_value(|drag| drag.button_seen = false);
        self.release_pointer(ev);
        self.advance(0.0, Some(Travel { delta: (0.0, 0.0), direction: None }));
    }

    fn return_to_pose(self) {
        self.drag.update_value(|drag| drag.offset = (drag.pose.x, drag.pose.y));
        put(self.moved, self.drag.with_value(|drag| drag.offset));
    }

    fn release_pointer(self, ev: &PointerEvent) {
        if let Some(surface) = self.popup.surface.peek() {
            let _ = surface.release_pointer_capture(ev.pointer_id());
        }
    }

    /// Signale l'avancement du geste, une fois par changement.
    fn advance(self, progress: f64, travel: Option<Travel>) {
        let progress = if progress.is_finite() { progress.clamp(0.0, 1.0) } else { 0.0 };
        let (before, last) = self.drag.with_value(|drag| (drag.progress, drag.travel));
        let moved = travel.is_some() && travel != last;
        if progress == before && !moved {
            return;
        }
        self.drag.update_value(|drag| {
            drag.progress = progress;
            drag.travel = travel;
        });
        if let Some(travel) = travel {
            let direction = travel.direction.unwrap_or_else(|| self.direction.get_untracked());
            let delta = if direction.is_vertical() { travel.delta.1 } else { travel.delta.0 };
            if delta.abs() >= MIN_DISTANCE {
                self.start_nested_swipe();
            }
        }
        let height = self.height.get_untracked();
        let shown = match self.range.get_untracked().filter(|_| height > 0.0) {
            Some(range) => {
                let base = self.offset.get_untracked().unwrap_or(range.min);
                let moved = travel.map_or(0.0, |travel| travel.delta.1);
                range.progress((base + moved).clamp(0.0, height))
            }
            None => progress,
        };
        self.show_gesture(shown);
    }

    // -------------------------------------------------------------- relâchement

    fn let_go(self, gesture: &Gesture) {
        /// Au-delà, le pointeur s'est arrêté avant d'être relâché : sa dernière vitesse ne compte plus.
        const STALE: f64 = 80.0;
        const MIN_DURATION: f64 = 50.0;
        let drag = self.drag.get_value();
        let delta = drag.delta();
        let travel = Travel { delta, direction: drag.direction };
        self.forget_press();
        if !drag.active {
            self.advance(0.0, Some(travel));
            return;
        }
        self.set_swiping(false);
        self.drag.update_value(|drag| drag.button_seen = false);
        if let Some(ev) = gesture.pointer {
            self.release_pointer(ev);
        }
        let end = gesture.time();
        let lasted = match (drag.started_at, end) {
            (Some(start), Some(end)) if end > start => Some((end - start).max(MIN_DURATION)),
            _ => None,
        };
        let average = lasted.map_or((0.0, 0.0), |lasted| (delta.0 / lasted, delta.1 / lasted));
        // La dernière position est aussi le dernier relevé : seule son ancienneté peut annuler la vitesse.
        let stopped = matches!((drag.sample, end), (Some((_, at)), Some(end)) if end - at > STALE);
        let last = if stopped { (0.0, 0.0) } else { drag.velocity };
        let decision = self.decide(&Release { delta, average, last }, drag.direction);
        let own = self.direction.get_untracked();
        let closes = decision.unwrap_or_else(|| !drag.cancelled && own.along(delta) > drag.threshold);
        if closes {
            put(self.dismissed, true);
            self.dismiss(gesture.event);
        } else {
            self.return_to_pose();
            self.advance(0.0, Some(travel));
        }
    }

    /// `None` : seule la distance parcourue compte.
    fn decide(self, release: &Release, direction: Option<SwipeDirection>) -> Option<bool> {
        if self.has_points() {
            return self.decide_stop(release);
        }
        let decided = direction.zip(self.popup.surface.peek()).map(|(direction, surface)| {
            let size = (f64::from(surface.offset_width()), f64::from(surface.offset_height()));
            let distance = direction.along(release.delta);
            let fast = direction.along(release.average) >= FAST;
            let closes = distance > 0.0 && (fast || distance > threshold(size, direction));
            if closes {
                self.start_release(direction, release, 0.0);
            }
            closes
        });
        if decided != Some(true) {
            self.clear_release();
        }
        decided
    }

    /// Choisit le palier d'arrivée, d'après la position et l'élan du geste.
    fn decide_stop(self, release: &Release) -> Option<bool> {
        /// Distance ajoutée par l'élan, en pixels pour une vitesse de 1.
        const REACH: f64 = 300.0;
        const MAX_SPEED: f64 = 4.0;
        let own = self.direction.get_untracked();
        let (height, stops) = (self.height.get_untracked(), self.stops.get_untracked());
        if !own.is_vertical() || height <= 0.0 || stops.is_empty() {
            self.clear_release();
            return None;
        }
        let dragged = own.along(release.delta);
        let heading = sign(dragged);
        let mut speed = own.along(release.last);
        // Un doigt qui revient un peu en arrière en se levant ne change pas d'avis.
        if dragged.abs() >= MIN_DISTANCE && speed != 0.0 && sign(speed) != heading {
            speed = own.along(release.average);
        }
        let base = self.offset.get_untracked().unwrap_or(0.0);
        let dropped = (base + dragged).clamp(0.0, height);
        let reach = if speed.abs() >= FAST { speed.clamp(-MAX_SPEED, MAX_SPEED) * REACH } else { 0.0 };
        let close = || {
            self.abandoned.set_value(Some(self.active.get_untracked()));
            self.settings.active.set(None);
            self.start_release(own, release, base);
            Some(true)
        };
        let settle = |point: SnapPoint| {
            self.settings.active.set(Some(point));
            self.clear_release();
            Some(false)
        };
        if !self.settings.sequential {
            let target = (dropped + reach).clamp(0.0, height);
            let stop = closest(&stops, target, |stop| stop.offset)?;
            if (speed >= FAST && dragged > 0.0) || (target - height).abs() < (target - stop.offset).abs() {
                return close();
            }
            return settle(stop.value);
        }
        let mut ordered = stops;
        ordered.sort_by(|a, b| a.offset.total_cmp(&b.offset));
        let current = closest(&ordered, base, |stop| stop.offset)?;
        let mut stop = closest(&ordered, dropped, |stop| stop.offset)?;
        let mut target = dropped;
        if heading != 0 && sign(speed) == heading && speed.abs() >= FAST {
            let at = ordered.iter().position(|stop| *stop == current)?;
            match at.checked_add_signed(heading).and_then(|at| ordered.get(at)) {
                Some(next) => {
                    let short = if heading > 0 { target < next.offset } else { target > next.offset };
                    if short {
                        (stop, target) = (*next, next.offset);
                    }
                }
                None if heading > 0 => return close(),
                None => {}
            }
        }
        if (target - height).abs() < (target - stop.offset).abs() { close() } else { settle(stop.value) }
    }

    /// Lance l'animation de sortie sans attendre, pour que le tiroir ne s'arrête pas sous le doigt.
    /// `base` est le décalage du palier quitté, vers le bord d'attache.
    fn start_release(self, direction: SwipeDirection, release: &Release, base: f64) {
        let Some(surface) = self.popup.surface.peek() else { return };
        self.finish_nested_swipe();
        self.mark_dismissed(true);
        let _ = web_sys::HtmlElement::style(&surface).remove_property("transition");
        let _ = surface.set_attribute(ENDING, "");
        put(self.strength, exit_strength(&surface, direction, release, base));
    }

    // -------------------------------------------------------------- doigt

    fn touch_start(self, ev: &TouchEvent, from_pen: bool) {
        let set = |touch: Touching| self.drag.update_value(|drag| drag.touch = touch);
        if from_pen || !self.accepts_gestures() {
            return set(Touching::default());
        }
        let Some(touch) = ev.touches().get(0) else { return };
        if on_range_input(ev) {
            return set(Touching::default());
        }
        let at = point_of(&touch);
        let root = self.viewport.peek();
        let target = target_of(ev);
        let elsewhere =
            target.as_ref().is_some_and(|target| root.as_ref().is_some_and(|root| !root.contains(Some(target))));
        if within(at_point(at).as_ref(), IGNORED) || elsewhere {
            return set(Touching { ignored: true, ..Touching::default() });
        }
        let direction = self.direction.get_untracked();
        let vertical = direction.is_vertical();
        let under = |vertical: bool| root.as_ref().and_then(|root| scrollable_under(target.as_ref(), root, vertical));
        let scrolled = under(vertical);
        set(Touching {
            ignored: false,
            tracked: true,
            start: at,
            last: at,
            scrolls: scrolled.is_some(),
            scrolls_across: under(!vertical).is_some(),
            allowed: scrolled.filter(|el| !at_edge(el, direction)).map(|_| false),
            native_scroll: false,
        });
        self.press(&Gesture::finger(ev));
    }

    /// Décide, à chaque mouvement du doigt, si la page garde le défilement ou si le geste le prend.
    fn hold_page(self, ev: &TouchEvent, root: &HtmlElement) {
        let mut touch = self.drag.with_value(|drag| drag.touch);
        let Some(at) = ev.touches().get(0).as_ref().map(point_of) else { return };
        if touch.ignored || !touch.tracked {
            return;
        }
        let direction = self.direction.get_untracked();
        let vertical = direction.is_vertical();
        let moved = if vertical { at.1 - touch.last.1 } else { at.0 - touch.last.0 };
        touch.last = at;
        let prevent = || {
            if ev.cancelable() {
                ev.prevent_default();
            }
        };
        if on_range_input(ev) {
            touch.allowed = Some(false);
        } else if ev.touches().length() != 2
            && !selects_text(root)
            && self.accepts_gestures()
            && !touch.scrolls_natively_across(at, vertical)
        {
            let scrolled = target_of(ev).filter(|_| touch.scrolls);
            let scrolled = scrolled.and_then(|target| scrollable_under(Some(&target), root, vertical));
            let page = |el: &Element| *el == *html() || el.tag_name() == "BODY";
            match scrolled.filter(|el| !page(el)) {
                None => prevent(),
                Some(_) if moved == 0.0 => {}
                Some(_) if touch.allowed == Some(true) => prevent(),
                Some(el) => {
                    let leaves = ev.cancelable() && direction.along((moved, moved)) > 0.0 && at_edge(&el, direction);
                    touch.allowed = Some(leaves);
                    if leaves {
                        ev.prevent_default();
                    }
                }
            }
        }
        self.drag.update_value(|drag| drag.touch = touch);
    }
}

impl Touching {
    /// Un geste franchement perpendiculaire au tiroir reste un défilement du contenu.
    fn scrolls_natively_across(&mut self, at: Point, vertical: bool) -> bool {
        if self.native_scroll || self.allowed == Some(true) || !self.scrolls_across {
            return self.native_scroll;
        }
        let (x, y) = ((at.0 - self.start.0).abs(), (at.1 - self.start.1).abs());
        let (along, across) = if vertical { (y, x) } else { (x, y) };
        self.native_scroll = across >= 6.0 && across > along + 2.0;
        self.native_scroll
    }
}

impl Drag {
    fn delta(&self) -> Point {
        (self.offset.0 - self.pose.x, self.offset.1 - self.pose.y)
    }

    /// Retient la position et la vitesse à cet instant.
    fn record(&mut self, time: Option<f64>) {
        /// Deux relevés trop proches donneraient une vitesse absurde.
        const MIN_INTERVAL: f64 = 16.0;
        let Some(time) = time else { return };
        if let Some((before, at)) = self.sample.filter(|(_, at)| time > *at) {
            let lasted = (time - at).max(MIN_INTERVAL);
            self.velocity = ((self.offset.0 - before.0) / lasted, (self.offset.1 - before.1) / lasted);
        }
        self.sample = Some((self.offset, time));
    }
}

fn threshold((width, height): Point, direction: SwipeDirection) -> f64 {
    (if direction.is_vertical() { height } else { width } * 0.5).max(MIN_DISTANCE)
}

/// Part de la durée de sortie, entre 0,1 et 1 : un geste vif finit vite.
fn exit_strength(surface: &HtmlElement, direction: SwipeDirection, release: &Release, base: f64) -> Option<f64> {
    const SPEED: (f64, f64) = (0.2, 4.0);
    const DURATION: (f64, f64) = (80.0, 360.0);
    const STRENGTH: (f64, f64) = (0.1, 1.0);
    let size = f64::from(if direction.is_vertical() { surface.offset_height() } else { surface.offset_width() });
    let left = size - (base + direction.along(release.delta));
    let (last, average) = (direction.along(release.last), direction.along(release.average));
    let speed = if last != 0.0 { last } else { average };
    if size <= 0.0 || left <= 0.0 || speed <= SPEED.0 {
        return None;
    }
    let lasts = (left / speed.min(SPEED.1)).clamp(DURATION.0, DURATION.1);
    let part = (lasts - DURATION.0) / (DURATION.1 - DURATION.0);
    Some((STRENGTH.0 + part * (STRENGTH.1 - STRENGTH.0)).clamp(STRENGTH.0, STRENGTH.1))
}

fn sign(value: f64) -> isize {
    if value == 0.0 { 0 } else { value.signum() as isize }
}
