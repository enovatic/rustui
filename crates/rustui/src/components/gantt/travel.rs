//! Défilement : centrage, périodes ajoutées près des bords, zoom, et panneaux qui avancent ensemble.

use super::gesture::{hold_cursor, is_rtl, now, scroll_left, set_scroll_left};
use super::model::{GanttCenter, GanttScale};
use super::store::{Board, Parts};
use crate::date::Moment;
use crate::overlay::dom::{
    Frame, Listener, Slot, hold, listen, listen_scroll, microtask, observe_size, query_all, scroll_of, set_scroll,
    target_of,
};
use crate::schedule::MomentRange;
use leptos::prelude::*;
use leptos::web_sys::{Element, Event, HtmlElement, KeyboardEvent, PointerEvent, TouchEvent, WheelEvent};
use send_wrapper::SendWrapper;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Un défilement prolonge l'axe s'il suit de près un geste de l'utilisateur, en millisecondes.
const INTENT: f64 = 1200.0;

/// Instant à garder en place, et où dans la partie visible.
#[derive(Clone, Copy)]
struct Anchor {
    at: f64,
    place: Place,
}

#[derive(Clone, Copy)]
enum Place {
    Start,
    Center,
    /// Distance au début de la partie visible, en pixels.
    At(f64),
}

/// Suivi du centrage automatique pour une échelle et une date données.
#[derive(Clone, Copy, Default)]
struct Managed {
    /// Une période a déjà été ajoutée de chaque côté.
    buffered: bool,
    /// L'utilisateur a pris la main : plus de centrage.
    taken: bool,
}

/// Ce qui relance le centrage.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Course {
    pub scale: GanttScale,
    pub date: Moment,
    pub native: bool,
    pub center: GanttCenter,
    pub infinite: bool,
    pub range: MomentRange,
}

#[derive(Clone, Copy)]
pub(super) struct Travel {
    board: Board,
    pub panning: RwSignal<bool>,
    /// Une période vient d'être ajoutée et la position n'est pas encore rétablie.
    locked: StoredValue<bool>,
    pending: StoredValue<Option<Anchor>>,
    intent: StoredValue<f64>,
    /// Instant au centre, plus précis que celui annoncé au reste du Gantt.
    center: StoredValue<Option<f64>>,
    managed: StoredValue<Managed>,
    /// Le panneau n'a pas encore de taille.
    waiting: StoredValue<bool>,
    report: Frame,
    listeners: StoredValue<Option<SendWrapper<Vec<Listener>>>>,
}

/// Distance défilée depuis le début de la ligne. De droite à gauche, le navigateur la donne négative.
pub(super) fn scroll_start(viewport: &HtmlElement) -> f64 {
    scroll_left(viewport).abs()
}

fn scroll_top(viewport: &HtmlElement) -> f64 {
    scroll_of(viewport, "scrollTop")
}

fn set_scroll_start(viewport: &HtmlElement, to: f64) {
    set_scroll_left(viewport, if is_rtl(viewport) { -to } else { to });
}

/// Position d'un pointeur sur un élément, depuis le début de la ligne : en fraction de sa largeur, puis en pixels
/// entiers de l'écran.
pub(super) fn track_point(el: &HtmlElement, x: f64) -> (f64, f64) {
    let rect = el.get_bounding_client_rect();
    let whole = (x + 0.5).floor();
    let (offset, snapped) =
        if is_rtl(el) { (rect.right() - x, rect.right() - whole) } else { (x - rect.left(), whole - rect.left()) };
    (if rect.width() > 0.0 { offset / rect.width() } else { 0.0 }, snapped)
}

impl Travel {
    pub fn new(board: Board) -> Self {
        Self {
            board,
            panning: RwSignal::new(false),
            locked: StoredValue::new(false),
            pending: StoredValue::new(None),
            intent: StoredValue::new(f64::NEG_INFINITY),
            center: StoredValue::new(None),
            managed: StoredValue::new(Managed::default()),
            waiting: StoredValue::new(false),
            report: Frame::new(),
            listeners: StoredValue::new(None),
        }
    }

    fn viewport(self) -> Option<HtmlElement> {
        self.board.parts.timeline_viewport()
    }

    // ---------------------------------------------------------------- centrage

    /// Remet la vue en place après chaque changement d'axe ou de zoom, une fois la page à jour.
    pub fn watch(self) {
        let board = self.board;
        Effect::new(move |before: Option<(Course, f64)>| {
            let course = Course {
                scale: board.scale.get(),
                date: board.date.get(),
                native: board.look.native_scroll.get(),
                center: board.look.initial_center.get(),
                infinite: board.look.infinite_scroll.get(),
                range: board.range.get().0,
            };
            let zoom = board.zoomed();
            microtask(move || {
                untrack(|| self.settle(course, before.map(|(course, _)| course), zoom, before.map(|(_, zoom)| zoom)))
            });
            (course, zoom)
        });
    }

    fn settle(self, course: Course, before: Option<Course>, zoom: f64, zoomed: Option<f64>) {
        if self.pending.try_get_value().is_none() {
            return;
        }
        if before != Some(course) {
            let key = |course: Course| (course.scale, course.date, course.native);
            if before.map(key) != Some(key(course)) {
                let managed = self.managed.get_value();
                // Au-delà de la limite de périodes, la date glisse : le voyage de l'utilisateur continue.
                let goes_on = managed.taken && self.board.slid.get_value();
                self.managed.set_value(if goes_on { managed } else { Managed::default() });
            }
            self.manage(course);
        }
        // Un zoom imposé par l'appelant garde le centre en place.
        if zoomed.is_some_and(|before| before != zoom) && self.pending.with_value(Option::is_none) {
            self.pending.set_value(self.center.get_value().map(|at| Anchor { at, place: Place::Center }));
        }
        self.seat(course.range);
        self.report();
    }

    fn manage(self, course: Course) {
        let mut managed = self.managed.get_value();
        if managed.taken {
            return;
        }
        let Some(viewport) = self.viewport() else { return };
        if viewport.client_width() == 0 {
            self.waiting.set_value(true);
            return;
        }
        // Une période d'avance de chaque côté : le premier défilement ne redimensionne pas la barre.
        if course.infinite && !managed.buffered {
            managed.buffered = true;
            self.managed.set_value(managed);
            self.board.extend(true);
            self.board.extend(false);
            return;
        }
        if viewport.scroll_width() <= viewport.client_width() {
            return;
        }
        let target = match course.center {
            GanttCenter::At(at) => at,
            GanttCenter::Anchor => course.date,
            GanttCenter::Now => {
                let now = self.board.clock();
                if self.board.range.get_untracked().1.contains(now) { now } else { course.date }
            }
        };
        self.show(&viewport, course.range, Anchor { at: target.millis() as f64, place: Place::Center });
    }

    /// Place un instant dans la partie visible.
    fn show(self, viewport: &HtmlElement, range: MomentRange, anchor: Anchor) {
        let fraction = ((anchor.at - range.start.millis() as f64) / range.length() as f64).clamp(0.0, 1.0);
        let offset = match anchor.place {
            Place::Start => 0.0,
            Place::Center => f64::from(viewport.client_width()) / 2.0,
            Place::At(offset) => offset,
        };
        set_scroll_start(viewport, (fraction * f64::from(viewport.scroll_width()) - offset).max(0.0));
    }

    fn seat(self, range: MomentRange) {
        if let (Some(viewport), Some(anchor)) = (self.viewport(), self.pending.get_value()) {
            if viewport.client_width() == 0 {
                self.waiting.set_value(true);
            } else {
                self.pending.set_value(None);
                self.show(&viewport, range, anchor);
            }
        }
        self.locked.set_value(false);
    }

    /// Instant situé à cette distance du début de la partie visible.
    fn instant_at(self, viewport: &HtmlElement, offset: f64) -> f64 {
        let range = self.board.range.get_untracked().0;
        let fraction = (scroll_start(viewport) + offset) / f64::from(viewport.scroll_width()).max(1.0);
        range.start.millis() as f64 + fraction * range.length() as f64
    }

    /// Annonce l'instant au centre, pour que le titre nomme ce que l'on regarde. Une seule fois par période.
    fn report(self) {
        if self.report.is_pending() {
            return;
        }
        let Self { board, .. } = self;
        self.report.request(move || {
            let Some(viewport) = self.viewport() else { return };
            let at = self.instant_at(&viewport, f64::from(viewport.client_width()) / 2.0);
            self.center.set_value(Some(at));
            let at = Moment::from_millis(at as i64);
            let (scale, zone) = (board.scale.get_untracked(), board.rules.zone.get_untracked());
            let period = |at| scale.ranges(at, zone, board.rules.week_start.get_untracked()).1;
            if board.center.get_untracked().map(period) != Some(period(at)) {
                board.center.set(Some(at));
            }
        });
    }

    // ---------------------------------------------------------------- périodes ajoutées

    fn extend(self, viewport: &HtmlElement, before: bool) {
        self.locked.set_value(true);
        self.managed.update_value(|managed| managed.taken = true);
        self.pending.set_value(Some(Anchor { at: self.instant_at(viewport, 0.0), place: Place::Start }));
        if !self.board.extend(before) {
            self.pending.set_value(None);
            self.locked.set_value(false);
        }
    }

    /// L'axe tient dans le panneau, ou une période est déjà en route.
    fn cannot_extend(self, viewport: &HtmlElement) -> bool {
        !self.board.look.infinite_scroll.get_untracked()
            || self.locked.get_value()
            || viewport.scroll_width() <= viewport.client_width() + 8
    }

    fn scrolled(self, viewport: &HtmlElement) {
        self.report();
        if self.cannot_extend(viewport) || now() - self.intent.get_value() > INTENT {
            return;
        }
        let edge = self.board.look.metrics.get_untracked().infinite_scroll_edge;
        let from_start = scroll_start(viewport);
        let from_end = f64::from(viewport.scroll_width() - viewport.client_width()) - from_start;
        if from_start < edge {
            self.extend(viewport, true);
        } else if from_end < edge {
            self.extend(viewport, false);
        }
    }

    /// Arrêté au bord, la molette ne fait plus défiler : c'est elle qui ajoute la période.
    fn wheeled(self, viewport: &HtmlElement, ev: &WheelEvent) {
        if ev.delta_x() == 0.0 || self.cannot_extend(viewport) {
            return;
        }
        let toward_start = (ev.delta_x() < 0.0) != is_rtl(viewport);
        let start = scroll_start(viewport);
        if toward_start && start <= 0.0 {
            self.extend(viewport, true);
        } else if !toward_start && start + f64::from(viewport.client_width()) >= f64::from(viewport.scroll_width() - 1)
        {
            self.extend(viewport, false);
        }
    }

    // ---------------------------------------------------------------- zoom

    /// Change le zoom d'un cran, autour du centre.
    pub fn zoom_by(self, steps: f64) {
        let Self { board, .. } = self;
        let zoom = untrack(|| board.zoomed());
        if !board.zoom.is_controlled()
            && let Some(viewport) = self.viewport()
        {
            let at = self.instant_at(&viewport, f64::from(viewport.client_width()) / 2.0);
            self.pending.set_value(Some(Anchor { at, place: Place::Center }));
        }
        let step = board.look.zoom_range.get_untracked().step;
        board.set_zoom(((zoom + steps * step) * 100.0).round() / 100.0);
    }

    /// Zoome autour du pointeur. Continu : un pincement envoie des dizaines de petits pas.
    fn zoom_at(self, viewport: &HtmlElement, ev: &WheelEvent) {
        let Self { board, .. } = self;
        if !board.look.wheel_zoom.get_untracked() {
            return;
        }
        let zoom = untrack(|| board.zoomed());
        let range = board.look.zoom_range.get_untracked();
        let unit = [1.0, 16.0, 400.0][ev.delta_mode().min(2) as usize];
        let next = (zoom * (-ev.delta_y() * unit * 0.002).exp()).max(range.min).min(range.max);
        // À la limite, le geste revient au navigateur, qui zoome la page.
        if (next - zoom).abs() < 1e-4 {
            return;
        }
        ev.prevent_default();
        if !board.zoom.is_controlled() {
            let (_, offset) = track_point(viewport, f64::from(ev.client_x()));
            self.pending.set_value(Some(Anchor { at: self.instant_at(viewport, offset), place: Place::At(offset) }));
        }
        board.set_zoom((next * 10_000.0).round() / 10_000.0);
    }

    // ---------------------------------------------------------------- panneaux liés

    /// Suit la partie défilante de l'axe.
    pub fn follow_timeline(self, viewport: Slot) {
        Effect::new(move |_| {
            let Some(viewport) = viewport.get() else { return };
            mirror(&viewport, self.board.parts, Parts::tree_viewport);
            observe_size(&viewport, {
                let viewport = viewport.clone();
                move || {
                    if viewport.client_width() > 0 && self.waiting.try_update_value(std::mem::take) == Some(true) {
                        untrack(|| self.resume());
                    }
                }
            });
            let el = viewport.clone();
            hold(listen::<Event>(&viewport, "scroll", false, move |_| self.scrolled(&el)));
            let el = viewport.clone();
            hold(listen_scroll::<WheelEvent>(&viewport, "wheel", false, move |ev| {
                if ev.ctrl_key() || ev.meta_key() {
                    self.zoom_at(&el, &ev);
                    return;
                }
                self.mark_intent();
                self.wheeled(&el, &ev);
                if !self.board.look.native_scroll.get_untracked() {
                    self.scroll_both(&ev);
                }
            }));
            hold(listen_scroll::<TouchEvent>(&viewport, "touchstart", true, move |_| self.mark_intent()));
            hold(listen::<KeyboardEvent>(&viewport, "keydown", false, move |_| self.mark_intent()));
        });
    }

    fn resume(self) {
        let board = self.board;
        let course = Course {
            scale: board.scale.get(),
            date: board.date.get(),
            native: board.look.native_scroll.get(),
            center: board.look.initial_center.get(),
            infinite: board.look.infinite_scroll.get(),
            range: board.range.get().0,
        };
        self.manage(course);
        self.seat(course.range);
        self.report();
    }

    /// Suit la partie défilante de l'arbre.
    pub fn follow_tree(self, viewport: Slot) {
        Effect::new(move |_| {
            let Some(viewport) = viewport.get() else { return };
            mirror(&viewport, self.board.parts, Parts::timeline_viewport);
            hold(listen_scroll::<WheelEvent>(&viewport, "wheel", false, move |ev| {
                if !ev.ctrl_key() && !ev.meta_key() {
                    self.scroll_both(&ev);
                }
            }));
        });
    }

    /// Fait défiler les deux panneaux dans la même image : recopier l'un sur l'autre après coup les décalerait.
    fn scroll_both(self, ev: &WheelEvent) {
        if ev.delta_y().abs() <= ev.delta_x().abs() {
            return;
        }
        let parts = self.board.parts;
        let Some(timeline) = parts.timeline_viewport() else { return };
        let height = f64::from(timeline.client_height());
        let unit = [1.0, 16.0, height][ev.delta_mode().min(2) as usize];
        if self.board.look.native_scroll.get_untracked() {
            ev.prevent_default();
            set_scroll(&timeline, scroll_top(&timeline) + ev.delta_y() * unit);
            return;
        }
        let most = f64::from(timeline.scroll_height()) - height;
        if most <= 0.0 {
            return;
        }
        ev.prevent_default();
        let next = (scroll_top(&timeline) + ev.delta_y() * unit).min(most).max(0.0);
        set_scroll(&timeline, next);
        if let Some(tree) = parts.tree_viewport() {
            set_scroll(&tree, next);
        }
    }

    fn mark_intent(self) {
        self.intent.set_value(now());
    }

    /// Un appui ne compte que là où il peut faire défiler : les barres de défilement, ou la zone native.
    pub fn pressed(self, ev: &PointerEvent) {
        const SCROLLS: &str =
            "[data-slot=scroll-area-scrollbar], [data-slot=gantt-timeline-header], [data-gantt-native-scroll]";
        if target_of(ev).is_some_and(|target| target.closest(SCROLLS).ok().flatten().is_some()) {
            self.mark_intent();
        }
    }

    /// Fait défiler l'axe en tirant son fond ou son en-tête, après quelques pixels.
    pub fn begin_pan(self, ev: &PointerEvent) {
        if ev.button() != 0 {
            return;
        }
        let Some(viewport) = self.viewport() else { return };
        let (same, from, left) = (ev.pointer_id(), f64::from(ev.client_x()), scroll_left(&viewport));
        let active = Rc::new(Cell::new(false));
        let moving = Rc::clone(&active);
        let moved = move |ev: PointerEvent| {
            let travelled = f64::from(ev.client_x()) - from;
            if ev.pointer_id() != same || (!moving.get() && travelled.abs() < 4.0) {
                return;
            }
            if !moving.replace(true) {
                self.board.gestures.mark_end();
                self.panning.set(true);
            }
            self.mark_intent();
            hold_cursor(Some("grabbing"));
            set_scroll_left(&viewport, left - travelled);
        };
        let ended = move || {
            self.release();
            hold_cursor(None);
            if active.get() {
                self.panning.set(false);
            }
        };
        self.press(same, moved, ended);
    }

    /// Suit un pointeur appuyé jusqu'à son relâchement, même hors de l'élément.
    pub fn press(self, same: i32, moved: impl Fn(PointerEvent) + 'static, ended: impl Fn() + Clone + 'static) {
        self.release();
        let window = window();
        let end = |name| {
            let ended = ended.clone();
            listen::<PointerEvent>(&window, name, false, move |ev| {
                if ev.pointer_id() == same {
                    ended();
                }
            })
        };
        let listeners =
            vec![listen::<PointerEvent>(&window, "pointermove", false, moved), end("pointerup"), end("pointercancel")];
        self.listeners.set_value(Some(SendWrapper::new(listeners)));
    }

    /// Oublie le pointeur suivi. Ses fonctions peuvent être en train de s'exécuter : elles partent un peu plus tard.
    pub fn release(self) {
        let listeners = self.listeners.try_update_value(Option::take).flatten();
        microtask(move || drop(listeners));
    }
}

/// Recopie la position verticale d'un panneau sur l'autre. Un défilement horizontal ne touche à rien.
fn mirror(source: &HtmlElement, parts: Parts, other: fn(Parts) -> Option<HtmlElement>) {
    let el = source.clone();
    let last = Cell::new(source.scroll_top());
    hold(listen::<Event>(source, "scroll", false, move |_| {
        let top = el.scroll_top();
        if last.replace(top) == top {
            return;
        }
        if let Some(other) = other(parts).filter(|other| other.scroll_top() != top) {
            set_scroll(&other, scroll_top(&el));
        }
    }));
}

/// Marque la ligne survolée dans les deux panneaux.
pub(super) fn link_hover(body: Slot) {
    const ROW: &str = "data-gantt-row-id";
    Effect::new(move |_| {
        let Some(body) = body.get() else { return };
        let current = Rc::new(RefCell::new(None::<String>));
        let el = body.clone();
        let apply = Rc::new(move |id: Option<String>| {
            if *current.borrow() == id {
                return;
            }
            for row in query_all(&el, "[data-gantt-row-id]") {
                let own = row.get_attribute(ROW);
                if own == id {
                    let _ = row.set_attribute("data-hover", "");
                } else if own == *current.borrow() {
                    let _ = row.remove_attribute("data-hover");
                }
            }
            *current.borrow_mut() = id;
        });
        let leave = Rc::clone(&apply);
        hold(listen::<PointerEvent>(&body, "pointerover", false, move |ev| {
            let row = target_of(&ev).and_then(|target: Element| target.closest("[data-gantt-row-id]").ok().flatten());
            apply(row.and_then(|row| row.get_attribute(ROW)));
        }));
        hold(listen::<PointerEvent>(&body, "pointerleave", false, move |_| leave(None)));
    });
}
