//! Gestes du calendrier d'évènements : déplacer un évènement, tirer un de ses bords, tracer un créneau.

use super::model::{is_bar, snapped};
use super::options::EventCalendarActivation;
use super::store::{Board, EventCalendarBlockReason, EventCalendarBlocked, EventCalendarDrag};
use crate::cn;
use crate::date::{Date, Moment, TimeZone};
use crate::overlay::dom::{
    Listener, body, css, current_of, listen, microtask, num, query_all, rounded_for_screen, scroll_of, set_scroll,
    set_style, style_of,
};
use crate::schedule::{Occurrence, ProposedUpdate, ScheduleSelection, ScheduleSlot, UpdateSource};
use leptos::leptos_dom::helpers::{AnimationFrameRequestHandle, TimeoutHandle};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{DomRect, Event, HtmlElement, KeyboardEvent, PointerEvent};
use send_wrapper::SendWrapper;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

const MINUTE: i64 = 60_000;

/// Temps écoulé depuis l'ouverture de la page, en millisecondes.
fn now() -> f64 {
    window().performance().map_or(0.0, |clock| clock.now())
}

#[derive(Clone)]
pub(super) enum Gesture {
    Move(Occurrence),
    /// Bord tiré : le début si vrai, la fin sinon.
    Resize(Occurrence, bool),
    /// Tracé d'un créneau à partir de ce jour. Vrai pour des journées entières.
    Create(Date, bool),
}

impl Gesture {
    fn occurrence(&self) -> Option<&Occurrence> {
        match self {
            Self::Move(one) | Self::Resize(one, _) => Some(one),
            Self::Create(..) => None,
        }
    }

    fn source(&self) -> UpdateSource {
        match self {
            Self::Resize(_, true) => UpdateSource::ResizeStart,
            Self::Resize(_, false) => UpdateSource::ResizeEnd,
            _ => UpdateSource::Drag,
        }
    }
}

/// Geste en cours, et moments des derniers appuis.
#[derive(Clone, Copy)]
pub(super) struct Gestures {
    session: StoredValue<Option<SendWrapper<Rc<Session>>>>,
    /// Suit un appui qui ne peut pas aboutir.
    refusal: StoredValue<Option<SendWrapper<Rc<Refusal>>>>,
    ended: StoredValue<f64>,
    /// Dernier appui sur un évènement, ou son relâchement.
    pressed: StoredValue<f64>,
    press: StoredValue<Option<SendWrapper<Listener>>>,
}

impl Gestures {
    pub fn new() -> Self {
        let own = Self {
            session: StoredValue::new(None),
            refusal: StoredValue::new(None),
            ended: StoredValue::new(f64::NEG_INFINITY),
            pressed: StoredValue::new(f64::NEG_INFINITY),
            press: StoredValue::new(None),
        };
        on_cleanup(move || own.cancel());
        own
    }

    /// Un clic qui suit de près la fin d'un geste en fait partie.
    pub fn just_ended(self) -> bool {
        now() - self.ended.get_value() < 250.0
    }

    /// Un appui sur un évènement vient de finir : le clic qui retombe sur la grille n'ouvre pas de créneau.
    pub fn just_pressed(self) -> bool {
        now() - self.pressed.get_value() < 300.0
    }

    /// Retient l'appui sur un évènement, jusqu'à son relâchement.
    pub fn mark_press(self) {
        self.pressed.set_value(now());
        let held = Cell::new(true);
        let listener = listen::<PointerEvent>(&window(), "pointerup", true, move |_| {
            if held.replace(false) {
                self.pressed.try_set_value(now());
            }
        });
        self.press.set_value(Some(SendWrapper::new(listener)));
    }

    /// Abandonne le geste en cours, sans rien changer.
    pub fn cancel(self) {
        if let Some(session) = self.session.try_get_value().flatten() {
            session.cancel();
        }
        if let Some(refusal) = self.refusal.try_get_value().flatten() {
            refusal.finish();
        }
    }
}

// ------------------------------------------------------------------ grille mesurée

/// Colonne graduée en minutes.
struct Column {
    day: Date,
    rect: DomRect,
    start: i64,
    end: i64,
    resource: Option<String>,
}

/// Grille mesurée une seule fois, au début du geste : la remesurer à chaque mouvement ralentirait une longue page.
struct Surface {
    columns: Vec<Column>,
    /// Cases d'un jour : le mois, et la rangée des journées entières.
    cells: Vec<(Date, DomRect)>,
    viewport: Option<(HtmlElement, DomRect)>,
    /// Défilement au début du geste, puis à présent.
    scroll: (f64, f64),
}

impl Surface {
    fn of(board: Board, origin: &HtmlElement, zone: TimeZone) -> Option<Self> {
        // Un évènement de la liste « +N » est hors du calendrier : on part alors de la racine.
        let view = ["time-grid", "resource-view", "month-view"].iter().find_map(|name| {
            let near = origin.closest(&format!("[data-slot=event-calendar-{name}]")).ok().flatten();
            near.and_then(|near| near.dyn_into::<HtmlElement>().ok())
        });
        let root = view.or_else(|| board.root.peek())?;
        let (mut columns, mut cells) = (Vec::new(), Vec::new());
        for el in query_all(&root, "[data-ec-day]") {
            let number = |name: &str| el.get_attribute(name).and_then(|text| text.parse::<i64>().ok());
            let Some(day) = number("data-ec-day").map(|at| zone.date(Moment::from_millis(at))) else { continue };
            let rect = el.get_bounding_client_rect();
            match (number("data-ec-bounds-start"), number("data-ec-bounds-end")) {
                (Some(start), Some(end)) => {
                    columns.push(Column { day, rect, start, end, resource: el.get_attribute("data-ec-resource") });
                }
                _ => cells.push((day, rect)),
            }
        }
        let viewport = query_all(&root, "[data-slot=scroll-area-viewport]").into_iter().next();
        let scroll = viewport.as_ref().map_or(0.0, |viewport| scroll_of(viewport, "scrollTop"));
        let viewport = viewport.map(|viewport| {
            let rect = viewport.get_bounding_client_rect();
            (viewport, rect)
        });
        Some(Self { columns, cells, viewport, scroll: (scroll, scroll) })
    }

    /// Colonne sous cette position, ou la plus proche.
    fn column(&self, x: f64) -> Option<&Column> {
        let within = self.columns.iter().find(|column| x >= column.rect.left() && x < column.rect.right());
        let far = |column: &Column| (x - column.rect.left()).abs().min((x - column.rect.right()).abs());
        within.or_else(|| self.columns.iter().min_by(|a, b| far(a).total_cmp(&far(b))))
    }

    fn cell(&self, (x, y): (f64, f64)) -> Option<Date> {
        let holds = |rect: &DomRect| x >= rect.left() && x < rect.right() && y >= rect.top() && y < rect.bottom();
        self.cells.iter().find(|(_, rect)| holds(rect)).map(|(day, _)| *day)
    }

    /// Minute du jour à cette hauteur, défilement compris.
    fn minutes(&self, column: &Column, y: f64) -> f64 {
        let per_minute = column.rect.height() / (column.end - column.start).max(1) as f64;
        column.start as f64 + (y - column.rect.top() + self.scroll.1 - self.scroll.0) / per_minute
    }
}

// ------------------------------------------------------------------ geste

/// Place visée par le pointeur.
#[derive(Clone, Debug, PartialEq)]
struct Proposal {
    start: Moment,
    end: Moment,
    all_day: bool,
    by_day: bool,
    resource: Option<String>,
}

/// Point de l'évènement que tient le pointeur.
#[derive(Clone, Copy, Default)]
struct Grab {
    /// Minutes entre le haut de la partie saisie et le pointeur.
    offset: f64,
    /// Temps entre le début de l'évènement et celui de la partie saisie, qui peut être sur un autre jour.
    lead: i64,
    /// Durée de la partie saisie.
    length: i64,
    /// Rang du jour saisi dans un évènement de plusieurs jours.
    day: i64,
}

struct Session {
    board: Board,
    gesture: Gesture,
    origin: HtmlElement,
    start: PointerEvent,
    is_touch: bool,
    activation: EventCalendarActivation,
    zone: TimeZone,
    snap: i64,
    is_bar: bool,
    active: Cell<bool>,
    finished: Cell<bool>,
    valid: Cell<bool>,
    grab: Cell<Grab>,
    /// Minute où commence le tracé, retenue pour qu'elle ne bouge pas avec le défilement.
    anchor: Cell<Option<i64>>,
    surface: RefCell<Option<Surface>>,
    pointer: RefCell<PointerEvent>,
    proposed: RefCell<Option<Proposal>>,
    /// Copie qui suit le pointeur, et écart entre le pointeur et son coin.
    carry: RefCell<Option<(HtmlElement, f64, f64)>>,
    hint: RefCell<Option<HtmlElement>>,
    listeners: RefCell<Vec<Listener>>,
    scroll: Cell<Option<AnimationFrameRequestHandle>>,
    long_press: Cell<Option<TimeoutHandle>>,
}

fn point_of(ev: &PointerEvent) -> (f64, f64) {
    (f64::from(ev.client_x()), f64::from(ev.client_y()))
}

fn far_from(a: &PointerEvent, b: &PointerEvent) -> f64 {
    let ((ax, ay), (bx, by)) = (point_of(a), point_of(b));
    (ax - bx).hypot(ay - by)
}

fn make(slot: &str, class: &str) -> HtmlElement {
    let el: HtmlElement = document().create_element("div").expect("nom d'élément valide").unchecked_into();
    let _ = el.set_attribute("data-slot", slot);
    el.set_class_name(class);
    el
}

fn place(el: &HtmlElement, (x, y): (f64, f64)) {
    let (x, y) = (num(rounded_for_screen(x)), num(rounded_for_screen(y)));
    set_style(el, "transform", Some(&format!("translate3d({x}px, {y}px, 0)")));
}

fn hold_cursor(cursor: Option<&str>) {
    set_style(&body(), "cursor", cursor);
}

impl Session {
    // -------------------------------------------------------------- horaires

    fn proposal(&self) -> Option<Proposal> {
        let surface = self.surface.borrow();
        let surface = surface.as_ref()?;
        let (zone, snap) = (self.zone, self.snap);
        let at = point_of(&self.pointer.borrow());
        let from = point_of(&self.start);
        let days = |start: Moment, end: Moment, all_day| Proposal { start, end, all_day, by_day: true, resource: None };

        let one = match &self.gesture {
            Gesture::Create(day, all_day) => {
                if *all_day || surface.columns.is_empty() {
                    let here = surface.cell(at).unwrap_or(*day);
                    let (first, last) = (here.min(*day), here.max(*day));
                    return Some(days(zone.midnight(first), zone.midnight(last.add_days(1)), true));
                }
                let column = surface.column(from.0)?;
                let anchor = self.anchor.get().unwrap_or_else(|| snapped(surface.minutes(column, from.1), snap));
                self.anchor.set(Some(anchor));
                let here = snapped(surface.minutes(column, at.1), snap);
                let first = anchor.min(here).max(column.start);
                let last = anchor.max(here).max(first + snap).min(column.end);
                let midnight = zone.midnight(column.day);
                return Some(Proposal {
                    start: midnight.add_minutes(first),
                    end: midnight.add_minutes(last),
                    all_day: false,
                    by_day: false,
                    resource: column.resource.clone(),
                });
            }
            Gesture::Move(one) | Gesture::Resize(one, _) => one,
        };
        let (length, all_day) = (one.end - one.start, one.event.all_day);
        let is_move = matches!(self.gesture, Gesture::Move(_));
        let over = surface.cell(at);

        // Un évènement horaire posé sur la rangée des journées entières en devient une.
        if let Some(day) = over.filter(|_| is_move && !self.is_bar && !surface.columns.is_empty()) {
            return Some(days(zone.midnight(day), zone.midnight(day.add_days(1)), true));
        }
        if surface.columns.is_empty() || (self.is_bar && over.is_some()) {
            let day = over.or_else(|| surface.cell(from))?;
            return match self.gesture {
                Gesture::Resize(_, true) => {
                    let time = one.start - zone.start_of_day(one.start);
                    let start = zone.midnight(day) + time;
                    (start < one.end).then(|| days(start, one.end, all_day))
                }
                Gesture::Resize(_, false) => {
                    let time = if all_day { 0 } else { one.end - zone.start_of_day(one.end) };
                    let end = zone.midnight(day.add_days(i64::from(time == 0))) + time;
                    (end > one.start).then(|| days(one.start, end, all_day))
                }
                _ => {
                    let travelled = day.days_since(zone.date(one.start)) - self.grab.get().day;
                    let start = zone.add_days(one.start, travelled);
                    Some(days(start, start + length, all_day))
                }
            };
        }

        let column = surface.column(at.0)?;
        let midnight = zone.midnight(column.day);
        let minutes = surface.minutes(column, at.1);
        let timed = |start, end, resource| Some(Proposal { start, end, all_day: false, by_day: false, resource });
        if is_move {
            let grab = self.grab.get();
            // C'est la partie saisie qui reste dans la colonne. Le reste de l'évènement la suit.
            let own = (grab.length + MINUTE / 2).div_euclid(MINUTE);
            let start = snapped(minutes - grab.offset, snap).max(column.start).min(column.end - own);
            let start = midnight.add_minutes(start) + -grab.lead;
            return timed(start, start + length, column.resource.clone());
        }
        // Les deux bords se lisent dans le jour de la colonne, même quand l'évènement passe minuit.
        let minute = snapped(minutes, snap);
        let in_column = |at: Moment| (at - midnight + MINUTE / 2).div_euclid(MINUTE);
        if matches!(self.gesture, Gesture::Resize(_, true)) {
            let start = minute.max(column.start).min((in_column(one.end) - snap).min(column.end));
            let start = midnight.add_minutes(start);
            return if start < one.end { timed(start, one.end, None) } else { None };
        }
        let end = minute.min(column.end).max((in_column(one.start) + snap).max(column.start));
        let end = midnight.add_minutes(end);
        if end > one.start { timed(one.start, end, None) } else { None }
    }

    fn propose(&self) {
        let Some(proposal) = self.proposal() else { return };
        if self.proposed.borrow().as_ref() == Some(&proposal) {
            return;
        }
        *self.proposed.borrow_mut() = Some(proposal.clone());
        let board = self.board;
        let Some(one) = self.gesture.occurrence() else {
            let Proposal { start, end, all_day, resource, .. } = proposal;
            let slot = ScheduleSlot { start, end, all_day, resource_id: resource };
            if board.can_select(&slot) {
                board.draft.set(Some(slot));
            }
            return;
        };
        let update = self.update(one, &proposal);
        let valid = board.on.can_drop_event.is_none_or(|can| can.run(update));
        self.valid.set(valid);
        self.drag_page(valid);
        let Proposal { start, end, all_day, by_day, resource } = proposal;
        board.drag.set(Some(EventCalendarDrag {
            occurrence: one.clone(),
            source: self.gesture.source(),
            start,
            end,
            all_day,
            by_day,
            resource_id: resource,
            valid,
        }));
    }

    fn update(&self, one: &Occurrence, proposal: &Proposal) -> ProposedUpdate {
        ProposedUpdate {
            event: one.event.clone(),
            occurrence: Some(one.clone()),
            start: proposal.start,
            end: proposal.end,
            all_day: proposal.all_day,
            resource_id: proposal.resource.clone().or_else(|| one.event.resource_id.clone()),
            source: self.gesture.source(),
        }
    }

    // -------------------------------------------------------------- repères à l'écran

    fn drag_page(&self, valid: bool) {
        let _ = body().class_list().add_1("ec-dragging");
        hold_cursor(Some(match &self.gesture {
            _ if !valid => "not-allowed",
            Gesture::Resize(..) if self.is_bar => "ew-resize",
            Gesture::Resize(..) => "ns-resize",
            _ => "grabbing",
        }));
        set_style(&body(), "user-select", Some("none"));
    }

    /// Copie de l'évènement, posée au-dessus de la page. Dans la grille, il ne reste qu'un repère.
    fn lift(&self) {
        if !matches!(self.gesture, Gesture::Move(_)) {
            return;
        }
        let chip = self.origin.closest("[data-slot=event-calendar-event]").ok().flatten();
        let chip = chip.and_then(|chip| chip.dyn_into::<HtmlElement>().ok()).unwrap_or_else(|| self.origin.clone());
        let rect = chip.get_bounding_client_rect();
        let carry = make("event-calendar-drag-carry", &self.carry_class());
        let _ = carry.set_attribute("aria-hidden", "true");
        set_style(&carry, "width", Some(&format!("{}px", num(rect.width()))));
        set_style(&carry, "height", Some(&format!("{}px", num(rect.height()))));
        // Hors du calendrier, la copie n'hérite plus de sa typographie.
        let style = style_of(&chip);
        for name in ["font-size", "line-height"] {
            set_style(&carry, name, Some(&css(&style, name)));
        }
        place(&carry, (rect.left(), rect.top()));
        if let Ok(copy) = chip.clone_node_with_deep(true)
            && let Ok(copy) = copy.dyn_into::<HtmlElement>()
        {
            let _ = copy.remove_attribute("data-dragging");
            set_style(&copy, "width", Some("100%"));
            set_style(&copy, "height", Some("100%"));
            let _ = carry.append_child(&copy);
        }
        let _ = body().append_child(&carry);
        let (x, y) = point_of(&self.start);
        *self.carry.borrow_mut() = Some((carry, x - rect.left(), y - rect.top()));
    }

    fn carry_class(&self) -> String {
        let classes = self.board.look.classes.get_untracked();
        cn!(
            "bg-background pointer-events-none fixed top-0 left-0 z-100 overflow-hidden rounded-sm opacity-90 shadow-md will-change-transform",
            classes.drag_carry.unwrap_or_default(),
            if self.valid.get() { "" } else { "ring-destructive/60 ring-1" },
            if self.valid.get() { "" } else { classes.drag_carry_invalid.unwrap_or_default() }
        )
    }

    /// Place la copie et le refus éventuel sous le pointeur.
    fn follow(&self) {
        let (x, y) = point_of(&self.pointer.borrow());
        if let Some((carry, dx, dy)) = &*self.carry.borrow() {
            place(carry, (x - dx, y - dy));
            let class = self.carry_class();
            if carry.class_name() != class {
                carry.set_class_name(&class);
            }
        }
        let mut hint = self.hint.borrow_mut();
        if self.valid.get() {
            if let Some(hint) = hint.take() {
                hint.remove();
            }
            return;
        }
        let hint = hint.get_or_insert_with(|| {
            let class = cn!(
                "bg-background text-destructive border-destructive/40 pointer-events-none fixed top-0 left-0 z-100 rounded-md border px-2 py-0.5 text-xs font-medium shadow-sm",
                self.board.look.classes.get_untracked().drop_hint.unwrap_or_default()
            );
            let hint = make("event-calendar-drop-hint", &class);
            hint.set_text_content(Some(self.board.rules.labels.get_untracked().drop_not_allowed));
            let _ = body().append_child(&hint);
            hint
        });
        place(hint, (x + 12.0, y + 16.0));
    }

    // -------------------------------------------------------------- déroulement

    fn activate(&self) {
        if self.active.replace(true) {
            return;
        }
        *self.surface.borrow_mut() = Surface::of(self.board, &self.origin, self.zone);
        if let (Gesture::Move(one), Some(surface)) = (&self.gesture, &*self.surface.borrow()) {
            self.grab.set(self.grabbed(one, surface));
        }
        self.drag_page(true);
        self.lift();
    }

    fn grabbed(&self, one: &Occurrence, surface: &Surface) -> Grab {
        let (zone, at) = (self.zone, point_of(&self.start));
        let mut grab = Grab { length: one.end - one.start, ..Grab::default() };
        if let Some(day) = surface.cell(at) {
            let first = zone.date(one.start);
            let last = zone.date((one.end + -1).max(one.start));
            // Depuis la liste « +N », la case sous le pointeur peut être étrangère à l'évènement.
            if day >= first && day <= last {
                grab.day = day.days_since(first);
            }
        }
        if let Some(column) = surface.column(at.0).filter(|_| !self.is_bar) {
            let midnight = zone.midnight(column.day);
            let start = one.start.max(midnight);
            let end = one.end.min(zone.midnight(column.day.add_days(1)));
            grab.lead = start - one.start;
            grab.length = end - start;
            grab.offset = surface.minutes(column, at.1) - (start - midnight) as f64 / MINUTE as f64;
        }
        grab
    }

    fn moved(self: &Rc<Self>, ev: PointerEvent) {
        let far = far_from(&ev, &self.start);
        *self.pointer.borrow_mut() = ev;
        if !self.active.get() {
            if self.is_touch {
                // Le doigt part avant la fin de l'appui long : il fait défiler.
                if far > self.activation.touch_tolerance {
                    self.cancel();
                }
                return;
            }
            let least = match self.gesture {
                Gesture::Create(..) => self.activation.create_distance,
                _ => self.activation.move_distance,
            };
            if far < least {
                return;
            }
            self.activate();
        }
        self.propose();
        self.scroll_near_edge();
        self.follow();
    }

    /// Fait défiler la grille quand le pointeur approche de son haut ou de son bas. Au-dessus, il vise la rangée des
    /// journées entières : elle est déjà visible.
    fn scroll_near_edge(self: &Rc<Self>) {
        if let Some(frame) = self.scroll.take() {
            frame.cancel();
        }
        let EventCalendarActivation { scroll_edge: edge, scroll_step: step, .. } = self.activation;
        let y = point_of(&self.pointer.borrow()).1;
        let by = match &*self.surface.borrow() {
            Some(Surface { viewport: Some((_, rect)), .. }) if y >= rect.top() => {
                if y < rect.top() + edge {
                    -step * ((rect.top() + edge - y) / edge)
                } else if y > rect.bottom() - edge {
                    step * ((y - (rect.bottom() - edge)) / edge).min(1.0)
                } else {
                    return;
                }
            }
            _ => return,
        };
        self.scroll_by(by);
    }

    fn scroll_by(self: &Rc<Self>, by: f64) {
        let session = Rc::clone(self);
        let frame = request_animation_frame_with_handle(move || {
            session.scroll.set(None);
            if session.finished.get() {
                return;
            }
            let moved = match session.surface.borrow_mut().as_mut() {
                Some(Surface { viewport: Some((viewport, _)), scroll, .. }) => {
                    let before = scroll_of(viewport, "scrollTop");
                    set_scroll(viewport, before + by);
                    // Le navigateur arrête le défilement au bord : seul compte ce qu'il a vraiment fait.
                    let moved = scroll_of(viewport, "scrollTop") - before;
                    scroll.1 += moved;
                    moved
                }
                _ => 0.0,
            };
            if moved != 0.0 {
                untrack(|| session.propose());
                session.scroll_by(by);
            }
        });
        self.scroll.set(frame.ok());
    }

    /// Rend la page dans l'état d'avant le geste.
    fn clean(&self) {
        if self.finished.replace(true) {
            return;
        }
        self.board.gestures.session.try_set_value(None);
        if let Some(frame) = self.scroll.take() {
            frame.cancel();
        }
        if let Some(timer) = self.long_press.take() {
            timer.clear();
        }
        if let Some((carry, ..)) = self.carry.borrow_mut().take() {
            carry.remove();
        }
        if let Some(hint) = self.hint.borrow_mut().take() {
            hint.remove();
        }
        let _ = body().class_list().remove_1("ec-dragging");
        hold_cursor(None);
        set_style(&body(), "user-select", None);
        // Un écouteur en train de s'exécuter ne peut pas être libéré tout de suite.
        let listeners = std::mem::take(&mut *self.listeners.borrow_mut());
        microtask(move || drop(listeners));
    }

    fn cancel(&self) {
        if self.finished.get() {
            return;
        }
        self.clean();
        if self.active.get() {
            self.board.gestures.ended.try_set_value(now());
            self.board.drag.try_set(None);
            self.board.draft.try_set(None);
        }
    }

    fn release(&self) {
        self.clean();
        if !self.active.get() {
            return;
        }
        let board = self.board;
        board.gestures.ended.set_value(now());
        let Some(one) = self.gesture.occurrence() else {
            let draft = board.draft.get_untracked();
            board.draft.set(None);
            if let Some(slot) = draft {
                let keys = board.state.selection.get_untracked().keys;
                board.state.selection.set(ScheduleSelection { keys, slot: Some(slot.clone()) });
                if let Some(select) = board.on.select_slot {
                    select.run(slot);
                }
            }
            return;
        };
        let drag = board.drag.get_untracked();
        board.drag.set(None);
        let Some(drag) = drag else { return };
        let same_resource = drag.resource_id.is_none() || drag.resource_id == one.event.resource_id;
        if drag.range() == one.range() && same_resource {
            return;
        }
        let EventCalendarDrag { start, end, all_day, by_day, resource_id, .. } = drag;
        let proposal = Proposal { start, end, all_day, by_day, resource: resource_id };
        if board.propose(self.update(one, &proposal)) {
            let time = untrack(|| board.event_time(crate::schedule::MomentRange::new(start, end), all_day));
            board.news.set(format!("{}, {time}", one.event.title));
        }
    }
}

/// Appui sur un évènement qui ne peut pas bouger : le curseur l'indique, et l'appelant est prévenu si l'on insiste.
struct Refusal {
    board: Board,
    start: PointerEvent,
    least: f64,
    blocked: EventCalendarBlocked,
    active: Cell<bool>,
    finished: Cell<bool>,
    listeners: RefCell<Vec<Listener>>,
}

impl Refusal {
    fn moved(&self, ev: &PointerEvent) {
        if self.active.get() || far_from(ev, &self.start) < self.least {
            return;
        }
        self.active.set(true);
        hold_cursor(Some("not-allowed"));
        let _ = body().class_list().add_1("ec-drag-blocked");
        if let Some(blocked) = self.board.on.drag_blocked {
            blocked.run(self.blocked.clone());
        }
    }

    fn finish(&self) {
        if self.finished.replace(true) {
            return;
        }
        self.board.gestures.refusal.try_set_value(None);
        if self.active.get() {
            hold_cursor(None);
            let _ = body().class_list().remove_1("ec-drag-blocked");
            self.board.gestures.ended.try_set_value(now());
        }
        let listeners = std::mem::take(&mut *self.listeners.borrow_mut());
        microtask(move || drop(listeners));
    }
}

impl Board {
    /// Commence un geste sur l'élément qui reçoit l'appui, si l'évènement le permet.
    pub fn begin(self, gesture: Gesture, ev: &PointerEvent) {
        let Some(origin) = current_of(ev).filter(|_| ev.button() == 0) else { return };
        let interactions = self.state.interactions.get_untracked();
        let (is_on, is_able) = match &gesture {
            Gesture::Move(one) => (interactions.drag, one.event.draggable),
            Gesture::Resize(one, _) => (interactions.resize, one.event.resizable),
            Gesture::Create(..) if !interactions.select_slot => return,
            Gesture::Create(..) => (true, true),
        };
        self.gestures.cancel();
        let activation = self.rules.activation.get_untracked();
        if let Some(one) = gesture.occurrence() {
            let reason = match (one.event.read_only, is_able, is_on) {
                (true, ..) => Some(EventCalendarBlockReason::ReadOnly),
                (_, false, _) => Some(EventCalendarBlockReason::Disabled),
                (_, _, false) => Some(EventCalendarBlockReason::InteractionsOff),
                _ => None,
            };
            if let Some(reason) = reason {
                let is_resize = matches!(gesture, Gesture::Resize(..));
                let blocked = EventCalendarBlocked { occurrence: one.clone(), is_resize, reason };
                self.refuse(blocked, ev, activation.move_distance);
                return;
            }
        }
        let zone = self.rules.zone.get_untracked();
        let is_touch = ev.pointer_type() == "touch";
        // Un bord tiré à la souris réagit dès l'appui. Au doigt, il attend l'appui long.
        let at_once = matches!(gesture, Gesture::Resize(..)) && !is_touch;
        let session = Rc::new(Session {
            board: self,
            is_bar: gesture.occurrence().is_some_and(|one| is_bar(one, zone)),
            gesture,
            start: ev.clone(),
            is_touch,
            activation,
            zone,
            snap: self.rules.snap.get_untracked().max(1),
            active: Cell::new(at_once),
            finished: Cell::new(false),
            valid: Cell::new(true),
            grab: Cell::default(),
            anchor: Cell::new(None),
            surface: RefCell::new(if at_once { Surface::of(self, &origin, zone) } else { None }),
            origin,
            pointer: RefCell::new(ev.clone()),
            proposed: RefCell::new(None),
            carry: RefCell::new(None),
            hint: RefCell::new(None),
            listeners: RefCell::new(Vec::new()),
            scroll: Cell::new(None),
            long_press: Cell::new(None),
        });
        let window = window();
        let same = ev.pointer_id();
        let on = |name, act: fn(&Rc<Session>, PointerEvent)| {
            let session = Rc::clone(&session);
            listen::<PointerEvent>(&window, name, false, move |ev| {
                if ev.pointer_id() == same && !session.finished.get() {
                    untrack(|| act(&session, ev));
                }
            })
        };
        let (blurred, escaped) = (Rc::clone(&session), Rc::clone(&session));
        *session.listeners.borrow_mut() = vec![
            on("pointermove", |session, ev| session.moved(ev)),
            on("pointerup", |session, _| session.release()),
            on("pointercancel", |session, _| session.cancel()),
            // La page perd le focus : elle pourrait ne jamais voir le relâchement.
            listen::<Event>(&window, "blur", false, move |_| {
                if blurred.active.get() {
                    blurred.cancel();
                }
            }),
            listen::<KeyboardEvent>(&window, "keydown", true, move |ev| {
                if ev.key() == "Escape" && !escaped.finished.get() {
                    ev.stop_propagation();
                    escaped.cancel();
                }
            }),
        ];
        if is_touch {
            let held = Rc::clone(&session);
            let wait = Duration::from_millis(activation.touch_delay as u64);
            let timer = set_timeout_with_handle(
                move || {
                    held.long_press.set(None);
                    if !held.finished.get() {
                        untrack(|| {
                            held.activate();
                            held.propose();
                        });
                    }
                },
                wait,
            );
            session.long_press.set(timer.ok());
        }
        self.gestures.session.set_value(Some(SendWrapper::new(session)));
    }

    fn refuse(self, blocked: EventCalendarBlocked, ev: &PointerEvent, least: f64) {
        let refusal = Rc::new(Refusal {
            board: self,
            start: ev.clone(),
            least,
            blocked,
            active: Cell::new(false),
            finished: Cell::new(false),
            listeners: RefCell::new(Vec::new()),
        });
        let window = window();
        let same = ev.pointer_id();
        let on = |name, act: fn(&Refusal, &PointerEvent)| {
            let refusal = Rc::clone(&refusal);
            listen::<PointerEvent>(&window, name, false, move |ev| {
                if ev.pointer_id() == same && !refusal.finished.get() {
                    untrack(|| act(&refusal, &ev));
                }
            })
        };
        let blurred = Rc::clone(&refusal);
        *refusal.listeners.borrow_mut() = vec![
            on("pointermove", |refusal, ev| refusal.moved(ev)),
            on("pointerup", |refusal, _| refusal.finish()),
            on("pointercancel", |refusal, _| refusal.finish()),
            listen::<Event>(&window, "blur", false, move |_| {
                if blurred.active.get() {
                    blurred.finish();
                }
            }),
        ];
        self.gestures.refusal.set_value(Some(SendWrapper::new(refusal)));
    }
}
