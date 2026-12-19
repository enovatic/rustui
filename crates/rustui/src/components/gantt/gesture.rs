//! Gestes sur les barres et les lignes : déplacer, changer un bord, tracer un créneau.

use super::model::{GanttOverlap, GanttResource, GanttScheduleMode, GanttSegment};
use super::store::{Board, GanttDrag};
use crate::date::{Moment, TimeZone};
use crate::overlay::dom::{Listener, body, css, listen, microtask, num, rounded_for_screen, set_style, style_of};
use crate::schedule::{MomentRange, Occurrence, ProposedUpdate, ScheduleSelection, ScheduleSlot, UpdateSource};
use leptos::leptos_dom::helpers::{AnimationFrameRequestHandle, TimeoutHandle};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{DomRect, Event, HtmlElement, KeyboardEvent, PointerEvent};
use send_wrapper::SendWrapper;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

const DAY_MINUTES: i64 = 24 * 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Move,
    ResizeStart,
    ResizeEnd,
    Create,
}

impl Kind {
    fn is_resize(self) -> bool {
        matches!(self, Self::ResizeStart | Self::ResizeEnd)
    }

    fn source(self) -> UpdateSource {
        match self {
            Self::Move | Self::Create => UpdateSource::Drag,
            Self::ResizeStart => UpdateSource::ResizeStart,
            Self::ResizeEnd => UpdateSource::ResizeEnd,
        }
    }
}

/// Geste en cours sur un Gantt, et fin du dernier.
#[derive(Clone, Copy)]
pub(super) struct Gestures {
    session: StoredValue<Option<SendWrapper<Rc<Session>>>>,
    ended: StoredValue<f64>,
}

impl Gestures {
    pub fn new() -> Self {
        let own = Self { session: StoredValue::new(None), ended: StoredValue::new(f64::NEG_INFINITY) };
        on_cleanup(move || own.cancel());
        own
    }

    /// Un clic qui suit de près la fin d'un geste en fait partie.
    pub fn just_ended(self) -> bool {
        now() - self.ended.get_value() < 250.0
    }

    pub fn mark_end(self) {
        self.ended.try_set_value(now());
    }

    /// Abandonne le geste en cours, sans rien changer.
    pub fn cancel(self) {
        if let Some(session) = self.session.try_get_value().flatten() {
            session.cancel();
        }
    }
}

/// Temps écoulé depuis l'ouverture de la page, en millisecondes.
pub(super) fn now() -> f64 {
    window().performance().map_or(0.0, |clock| clock.now())
}

pub(super) fn is_rtl(el: &HtmlElement) -> bool {
    css(&style_of(el), "direction") == "rtl"
}

pub(super) fn scroll_left(el: &HtmlElement) -> f64 {
    js_sys::Reflect::get(el, &"scrollLeft".into()).ok().and_then(|value| value.as_f64()).unwrap_or(0.0)
}

pub(super) fn set_scroll_left(el: &HtmlElement, to: f64) {
    let _ = js_sys::Reflect::set(el, &"scrollLeft".into(), &to.into());
}

/// Axe du temps mesuré au début du geste : les pixels y deviennent des instants.
struct Surface {
    rect: DomRect,
    range: MomentRange,
    /// Pas de la grille, en minutes.
    snap: i64,
    rtl: bool,
    zone: TimeZone,
}

impl Surface {
    fn of(board: Board) -> Option<Self> {
        let axis = board.parts.axis.peek()?;
        Some(Self {
            rect: axis.get_bounding_client_rect(),
            range: board.range.get_untracked().0,
            snap: board.snap(),
            rtl: is_rtl(&axis),
            zone: board.rules.zone.get_untracked(),
        })
    }

    /// Durée écoulée depuis le début de l'axe sous cette position, en millisecondes.
    fn at(&self, x: f64) -> f64 {
        let x = x.max(self.rect.left()).min(self.rect.right());
        let travelled = if self.rtl { self.rect.right() - x } else { x - self.rect.left() };
        travelled / self.rect.width() * self.range.length() as f64
    }

    /// Instant de la grille le plus proche. À la journée, ce sont de vrais minuits, même les jours de 23 ou 25 heures.
    fn snapped(&self, at: f64) -> Moment {
        if self.snap < DAY_MINUTES {
            let step = (self.snap * 60_000) as f64;
            return self.range.start + ((at / step + 0.5).floor() * step) as i64;
        }
        let at = self.range.start + at as i64;
        let start = self.zone.start_of_day(at);
        let end = self.zone.midnight(self.zone.date(at).add_days(1));
        if at - start < end - at { start } else { end }
    }

    fn is_midnight(&self, at: Moment) -> bool {
        self.zone.start_of_day(at) == at
    }

    /// Début le plus tardif qui laisse à l'occurrence au moins un pas de la grille.
    fn last_start(&self, end: Moment) -> Moment {
        if self.snap < DAY_MINUTES {
            return end.add_minutes(-self.snap);
        }
        let day = self.zone.date(end);
        self.zone.midnight(if self.is_midnight(end) { day.add_days(-1) } else { day })
    }

    fn first_end(&self, start: Moment) -> Moment {
        if self.snap < DAY_MINUTES {
            return start.add_minutes(self.snap);
        }
        self.zone.midnight(self.zone.date(start).add_days(1))
    }
}

/// Arrête une période au bord des voisins de l'occurrence. Ceux qui la chevauchent déjà ne comptent pas.
fn clamped(kind: Kind, range: MomentRange, anchor: MomentRange, others: &[MomentRange]) -> MomentRange {
    let (before, after): (Vec<MomentRange>, Vec<MomentRange>) =
        others.iter().copied().partition(|other| other.end <= anchor.start);
    let floor = before.iter().map(|other| other.end).max();
    let ceiling = after.iter().map(|other| other.start).filter(|start| *start >= anchor.end).min();
    let MomentRange { mut start, mut end } = range;
    match kind {
        Kind::ResizeStart => start = floor.map_or(start, |floor| start.max(floor)).min(end),
        Kind::ResizeEnd => end = ceiling.map_or(end, |ceiling| end.min(ceiling)).max(start),
        Kind::Move | Kind::Create => {
            let length = end - start;
            if let Some(ceiling) = ceiling.filter(|ceiling| end > *ceiling) {
                start = ceiling + -length;
            }
            // L'espace est plus court que la barre : elle se cale sur son début.
            if let Some(floor) = floor.filter(|floor| start < *floor) {
                start = floor;
            }
            end = start + length;
        }
    }
    MomentRange::new(start, end)
}

/// Ce qui suit le pointeur : la copie de la barre, ou le trait du bord tiré.
struct Follower {
    el: HtmlElement,
    /// Faux pour un contenu fourni par l'appelant, que la page retire elle-même.
    owned: bool,
}

/// Trait et horaires du bord tiré.
struct EdgeParts {
    line: HtmlElement,
    range: HtmlElement,
    dot: HtmlElement,
    days: HtmlElement,
}

struct Session {
    board: Board,
    kind: Kind,
    origin: HtmlElement,
    start: PointerEvent,
    is_touch: bool,
    occurrence: Option<Occurrence>,
    resource_id: Option<String>,
    overlap: GanttOverlap,
    neighbours: Vec<MomentRange>,
    active: Cell<bool>,
    finished: Cell<bool>,
    /// Le dernier horaire proposé chevauche un voisin alors que la ligne l'interdit.
    rejected: Cell<bool>,
    /// Écart entre le pointeur et le début de la barre, en millisecondes puis en pixels.
    grab: Cell<(f64, f64)>,
    /// Haut, largeur et hauteur de la barre à l'écran.
    bar: Cell<(f64, f64, f64)>,
    surface: RefCell<Option<Surface>>,
    pointer: RefCell<PointerEvent>,
    proposed: Cell<Option<MomentRange>>,
    follower: RefCell<Option<Follower>>,
    edge: RefCell<Option<EdgeParts>>,
    listeners: RefCell<Vec<Listener>>,
    scroll: Cell<Option<AnimationFrameRequestHandle>>,
    long_press: Cell<Option<TimeoutHandle>>,
}

pub(super) fn make(tag: &str, class: &str) -> HtmlElement {
    let el: HtmlElement = document().create_element(tag).expect("nom d'élément valide").unchecked_into();
    if !class.is_empty() {
        el.set_class_name(class);
    }
    el
}

fn color_of(one: &Occurrence) -> String {
    one.event.color.clone().unwrap_or_else(|| "var(--color-primary)".to_string())
}

/// Reprend la typographie du Gantt sur un élément posé à la racine de la page.
pub(super) fn adopt_typography(board: Board, el: &HtmlElement) {
    let Some(root) = board.parts.root.peek() else { return };
    let style = style_of(&root);
    for name in ["font-size", "line-height", "font-family", "letter-spacing", "direction"] {
        set_style(el, name, Some(&css(&style, name)));
    }
}

/// Curseur de toute la page pendant un geste. `None` le rend à la page.
pub(super) fn hold_cursor(cursor: Option<&str>) {
    set_style(&body(), "cursor", cursor);
    set_style(&body(), "user-select", cursor.map(|_| "none"));
}

impl Session {
    // -------------------------------------------------------------- horaires

    fn proposal(&self) -> Option<MomentRange> {
        let surface = self.surface.borrow();
        let surface = surface.as_ref()?;
        let x = f64::from(self.pointer.borrow().client_x());
        if self.kind == Kind::Create {
            let anchor = surface.snapped(surface.at(f64::from(self.start.client_x())));
            let here = surface.snapped(surface.at(x));
            let start = anchor.min(here);
            let least = surface.snap.max(self.board.rules.slot.get_untracked());
            return Some(MomentRange::new(start, anchor.max(here).max(start.add_minutes(least))));
        }
        let one = self.occurrence.as_ref()?;
        let own = one.range();
        let range = match self.kind {
            Kind::ResizeStart => {
                let start = surface.snapped(surface.at(x)).max(surface.range.start);
                MomentRange::new(start.min(surface.last_start(own.end)), own.end)
            }
            Kind::ResizeEnd => {
                let end = surface.snapped(surface.at(x)).min(surface.range.end);
                MomentRange::new(own.start, end.max(surface.first_end(own.start)))
            }
            Kind::Move | Kind::Create => {
                let start = surface.snapped(surface.at(x) - self.grab.get().0);
                // Une barre faite de jours entiers en garde le nombre, même à travers un changement d'heure.
                let whole = one.event.all_day || surface.is_midnight(own.start) && surface.is_midnight(own.end);
                let end = if one.is_milestone() {
                    start
                } else if surface.snap >= DAY_MINUTES && whole {
                    let zone = surface.zone;
                    let days = zone.date(own.end).days_since(zone.date(own.start)).max(1);
                    zone.midnight(zone.date(start).add_days(days))
                } else {
                    start + own.length()
                };
                MomentRange::new(start, end)
            }
        };
        Some(match self.overlap {
            GanttOverlap::Clamp => clamped(self.kind, range, own, &self.neighbours),
            _ => range,
        })
    }

    fn propose(&self) {
        let Some(range) = self.proposal().filter(|range| self.proposed.get() != Some(*range)) else { return };
        self.proposed.set(Some(range));
        let board = self.board;
        let MomentRange { start, end } = range;
        let Some(one) = &self.occurrence else {
            let slot = ScheduleSlot { start, end, all_day: false, resource_id: self.resource_id.clone() };
            if board.can_select(&slot) {
                board.draft.set(Some(slot));
            }
            return;
        };
        let clashes = || self.neighbours.iter().any(|other| other.start < end && other.end > start);
        self.rejected.set(self.overlap == GanttOverlap::Reject && clashes());
        let allowed = || board.on.can_drop_event.is_none_or(|can| can.run(self.update(one, range)));
        let valid = !self.rejected.get() && allowed();
        if let Some(parts) = &*self.edge.borrow() {
            self.name_range(parts, one, range);
            let color = if valid { color_of(one) } else { "var(--color-destructive)".to_string() };
            set_style(&parts.line, "background", Some(&color));
        }
        self.drag_page(valid);
        board.drag.set(Some(GanttDrag { occurrence: one.clone(), source: self.kind.source(), start, end, valid }));
    }

    fn update(&self, one: &Occurrence, range: MomentRange) -> ProposedUpdate {
        ProposedUpdate {
            event: one.event.clone(),
            occurrence: Some(one.clone()),
            start: range.start,
            end: range.end,
            all_day: one.event.all_day,
            resource_id: self.resource_id.clone(),
            source: self.kind.source(),
        }
    }

    // -------------------------------------------------------------- repères à l'écran

    fn drag_page(&self, valid: bool) {
        let _ = body().class_list().add_1("gantt-dragging");
        hold_cursor(Some(match self.kind {
            _ if !valid => "not-allowed",
            kind if kind.is_resize() => "ew-resize",
            _ => "grabbing",
        }));
    }

    /// Copie de la barre et de son titre, posée au-dessus de la page pour que rien ne la coupe.
    fn lift(&self) {
        let (_, width, height) = self.bar.get();
        let Some(one) = self.occurrence.as_ref().filter(|_| width > 0.0) else { return };
        if self.board.render.drag_preview.is_some() {
            return;
        }
        let color = color_of(one);
        let copy =
            make("div", "pointer-events-none fixed top-0 left-0 z-100 flex items-center gap-2 will-change-transform");
        let _ = copy.set_attribute("data-slot", "gantt-drag-overlay");
        adopt_typography(self.board, &copy);
        set_style(&copy, "height", Some(&format!("{}px", num(height))));
        let bar = if one.is_milestone() {
            let bar = make("div", "flex shrink-0 items-center justify-center");
            let diamond = make("span", "rotate-45 rounded-[2px] shadow-lg");
            let fill = format!("color-mix(in oklab, {color} 80%, var(--color-background))");
            let border = format!("1px solid {color}");
            for (name, value) in [("width", "10px"), ("height", "10px"), ("background", &fill), ("border", &border)] {
                set_style(&diamond, name, Some(value));
            }
            let _ = bar.append_child(&diamond);
            bar
        } else {
            let bar = make("div", "shrink-0 rounded-sm shadow-lg");
            let fill = format!("color-mix(in oklab, {color} 22%, var(--color-background))");
            let outline = format!("1px solid color-mix(in oklab, {color} 55%, transparent)");
            set_style(&bar, "background", Some(&fill));
            set_style(&bar, "outline", Some(&outline));
            bar
        };
        set_style(&bar, "width", Some(&format!("{}px", num(width))));
        set_style(&bar, "height", Some("100%"));
        let label = make("span", "text-foreground truncate font-medium whitespace-nowrap");
        label.set_text_content(Some(&one.event.title));
        let _ = copy.append_child(&bar);
        let _ = copy.append_child(&label);
        let _ = body().append_child(&copy);
        *self.follower.borrow_mut() = Some(Follower { el: copy, owned: true });
        self.follow();
    }

    /// Trait sur le bord tiré, avec les horaires et la durée au-dessus.
    fn mark_edge(&self) {
        let Some(one) = self.occurrence.as_ref().filter(|_| self.kind.is_resize()) else { return };
        let bar = self.origin.closest("[data-slot=gantt-bar]").ok().flatten();
        let rect = bar.map_or_else(|| self.origin.get_bounding_client_rect(), |bar| bar.get_bounding_client_rect());
        self.bar.set((rect.top(), rect.width(), rect.height()));
        if self.board.render.resize_indicator.is_some() {
            return;
        }
        let mark = make("div", "pointer-events-none fixed top-0 left-0 z-100 will-change-transform");
        let _ = mark.set_attribute("data-slot", "gantt-resize-indicator");
        adopt_typography(self.board, &mark);
        set_style(&mark, "height", Some(&format!("{}px", num(rect.height()))));
        let line = make("div", "h-full w-0.5 -translate-x-1/2 rounded-full");
        set_style(&line, "background", Some(&color_of(one)));
        let chip = make(
            "div",
            "bg-foreground text-background absolute bottom-full left-0 mb-1.5 flex -translate-x-1/2 items-center gap-1.5 rounded-md px-2 py-1 font-medium whitespace-nowrap",
        );
        let (range, days) = (make("span", ""), make("span", ""));
        let dot = make("span", "bg-background/40 size-1 shrink-0 rounded-full");
        let arrow =
            make("span", "bg-foreground absolute -bottom-1 left-1/2 size-2.5 -translate-x-1/2 rotate-45 rounded-[2px]");
        for hidden in [&dot, &arrow] {
            let _ = hidden.set_attribute("aria-hidden", "true");
        }
        for part in [&range, &dot, &days, &arrow] {
            let _ = chip.append_child(part);
        }
        let _ = mark.append_child(&line);
        let _ = mark.append_child(&chip);
        let _ = body().append_child(&mark);
        let parts = EdgeParts { line, range, dot, days };
        self.name_range(&parts, one, one.range());
        *self.edge.borrow_mut() = Some(parts);
        *self.follower.borrow_mut() = Some(Follower { el: mark, owned: true });
        self.follow();
    }

    fn name_range(&self, parts: &EdgeParts, one: &Occurrence, range: MomentRange) {
        let time = untrack(|| self.board.event_time(range, one.event.all_day));
        parts.range.set_text_content(Some(&time));
        let days = (range.length() as f64 / 86_400_000.0).round() as i64;
        let hidden = (days < 1).then_some("none");
        set_style(&parts.dot, "display", hidden);
        set_style(&parts.days, "display", hidden);
        if days >= 1 {
            let text = (self.board.rules.labels.get_untracked().duration_days)(days);
            parts.days.set_text_content(Some(&text));
        }
    }

    /// Place la copie ou le trait sous le pointeur. Verticalement, ils restent sur la ligne de la barre.
    fn follow(&self) {
        if self.follower.borrow().is_none()
            && let Some(el) = self.board.parts.preview.peek()
        {
            set_style(&el, "visibility", Some("visible"));
            *self.follower.borrow_mut() = Some(Follower { el, owned: false });
        }
        let follower = self.follower.borrow();
        let Some(follower) = follower.as_ref() else { return };
        let x = f64::from(self.pointer.borrow().client_x());
        let x = match (self.kind, &*self.surface.borrow()) {
            (Kind::Move, _) => x - self.grab.get().1,
            (_, Some(surface)) => x.max(surface.rect.left()).min(surface.rect.right()),
            (_, None) => return,
        };
        let (x, y) = (rounded_for_screen(x), rounded_for_screen(self.bar.get().0));
        set_style(&follower.el, "transform", Some(&format!("translate3d({}px, {}px, 0)", num(x), num(y))));
    }

    // -------------------------------------------------------------- déroulement

    fn activate(&self) {
        if self.active.replace(true) {
            return;
        }
        *self.surface.borrow_mut() = Surface::of(self.board);
        self.mark_edge();
        if self.kind == Kind::Move {
            if let (Some(one), Some(surface)) = (&self.occurrence, self.surface.borrow().as_ref()) {
                let x = f64::from(self.start.client_x());
                let rect = self.origin.get_bounding_client_rect();
                // Le vrai début, même hors de l'écran : sinon la barre sauterait au bord de l'axe.
                let start = (one.start - surface.range.start) as f64;
                self.grab.set((surface.at(x) - start, x - rect.left()));
                self.bar.set((rect.top(), rect.width(), rect.height()));
            }
            self.lift();
        }
        self.drag_page(true);
    }

    fn moved(self: &Rc<Self>, ev: PointerEvent) {
        let (dx, dy) = (ev.client_x() - self.start.client_x(), ev.client_y() - self.start.client_y());
        let far = f64::from(dx).hypot(f64::from(dy));
        *self.pointer.borrow_mut() = ev;
        if !self.active.get() {
            let activation = self.board.rules.activation.get_untracked();
            if self.is_touch {
                // Le doigt part avant la fin de l'appui long : il fait défiler.
                if far > activation.touch_tolerance {
                    self.cancel();
                }
                return;
            }
            let least = if self.kind == Kind::Create { activation.create_distance } else { activation.move_distance };
            if far < least {
                return;
            }
            self.activate();
        }
        self.advance();
        self.scroll_soon();
    }

    fn advance(self: &Rc<Self>) {
        self.propose();
        self.follow();
        if self.follower.borrow().is_none() && self.kind != Kind::Create {
            // Le contenu fourni par l'appelant arrive avec l'état qu'on vient de changer.
            let session = Rc::clone(self);
            microtask(move || {
                if !session.finished.get() {
                    session.follow();
                }
            });
        }
    }

    /// Fait défiler l'axe tant que le pointeur reste près d'un de ses bords.
    fn scroll_soon(self: &Rc<Self>) {
        let pending = self.scroll.take();
        if pending.is_some() {
            self.scroll.set(pending);
            return;
        }
        let session = Rc::clone(self);
        let frame = request_animation_frame_with_handle(move || {
            session.scroll.set(None);
            untrack(|| session.scroll());
        });
        self.scroll.set(frame.ok());
    }

    fn scroll(self: &Rc<Self>) {
        const EDGE: f64 = 24.0;
        const SPEED: f64 = 14.0;
        if self.finished.get() || !self.active.get() || self.surface.borrow().is_none() {
            return;
        }
        let Some(viewport) = self.board.parts.timeline_viewport() else { return };
        let rect = viewport.get_bounding_client_rect();
        let x = f64::from(self.pointer.borrow().client_x());
        let (past_left, past_right) = (rect.left() + EDGE - x, x - (rect.right() - EDGE));
        let speed = if past_left > 0.0 {
            -past_left / EDGE * SPEED
        } else if past_right > 0.0 {
            past_right / EDGE * SPEED
        } else {
            return;
        };
        let before = scroll_left(&viewport);
        set_scroll_left(&viewport, before + speed);
        if scroll_left(&viewport) == before {
            return;
        }
        if let (Some(surface), Some(axis)) = (self.surface.borrow_mut().as_mut(), self.board.parts.axis.peek()) {
            surface.rect = axis.get_bounding_client_rect();
        }
        self.propose();
        if self.kind.is_resize() {
            self.follow();
        }
        self.scroll_soon();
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
        let _ = self.origin.release_pointer_capture(self.start.pointer_id());
        if let Some(follower) = self.follower.borrow_mut().take().filter(|follower| follower.owned) {
            follower.el.remove();
        }
        let _ = body().class_list().remove_1("gantt-dragging");
        hold_cursor(None);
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
            self.board.gestures.mark_end();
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
        board.gestures.mark_end();
        let Some(one) = &self.occurrence else {
            let draft = board.draft.get_untracked();
            board.draft.set(None);
            if let Some(slot) = draft {
                let keys = board.selection.get_untracked().keys;
                board.selection.set(ScheduleSelection { keys, slot: Some(slot.clone()) });
                if let Some(select) = board.on.select_slot {
                    select.run(slot);
                }
            }
            return;
        };
        let drag = board.drag.get_untracked();
        board.drag.set(None);
        let Some(drag) = drag.filter(|_| !self.rejected.get()) else { return };
        let range = MomentRange::new(drag.start, drag.end);
        let refused = board.rules.enforce_can_drop.get_untracked() && !drag.valid;
        if refused || range == one.range() || !board.propose(self.update(one, range)) {
            return;
        }
        let time = untrack(|| board.event_time(range, one.event.all_day));
        board.news.set(format!("{}, {time}", one.event.title));
    }
}

impl Board {
    /// Pas de la grille, en minutes.
    pub fn snap(self) -> i64 {
        match self.scale.get() {
            super::GanttScale::Day => self.rules.snap.get(),
            _ => DAY_MINUTES,
        }
    }

    pub fn can_move(self, one: &Occurrence) -> bool {
        self.interactions.get().drag && !one.event.read_only && one.event.draggable
    }

    pub fn can_resize(self, one: &Occurrence) -> bool {
        self.interactions.get().resize && !one.event.read_only && one.event.resizable && one.end > one.start
    }

    /// Commence un geste sur l'élément qui reçoit l'appui.
    pub fn begin(self, kind: Kind, ev: &PointerEvent, segment: Option<&GanttSegment>, resource_id: Option<String>) {
        let origin = ev.current_target().and_then(|target| target.dyn_into::<HtmlElement>().ok());
        let Some(origin) = origin else { return };
        self.gestures.cancel();
        let occurrence = segment.map(|segment| segment.occurrence.clone());
        let own_mode = self.rules.resources.with_untracked(|resources| {
            let own = resource_id.as_deref().and_then(|id| GanttResource::find(resources, id));
            own.and_then(|own| own.schedule_mode)
        });
        let overlap = match own_mode.unwrap_or_else(|| self.look.schedule_mode.get_untracked()) {
            GanttScheduleMode::Single => GanttOverlap::Reject,
            GanttScheduleMode::Multiple => self.rules.overlap.get_untracked(),
        };
        let neighbours = match &occurrence {
            Some(one) if overlap != GanttOverlap::Allow && resource_id.is_some() => {
                self.occurrences.with_untracked(|all| {
                    let others = all.iter().filter(|other| other.key != one.key);
                    others.filter(|other| other.event.resource_id == resource_id).map(Occurrence::range).collect()
                })
            }
            _ => Vec::new(),
        };
        let is_touch = ev.pointer_type() == "touch";
        // Un bord tiré à la souris réagit dès l'appui. Au doigt, il attend l'appui long.
        let at_once = kind.is_resize() && !is_touch;
        let session = Rc::new(Session {
            board: self,
            kind,
            origin: origin.clone(),
            start: ev.clone(),
            is_touch,
            occurrence,
            resource_id,
            overlap,
            neighbours,
            active: Cell::new(at_once),
            finished: Cell::new(false),
            rejected: Cell::new(false),
            grab: Cell::new((0.0, 0.0)),
            bar: Cell::new((0.0, 0.0, 0.0)),
            surface: RefCell::new(if at_once { untrack(|| Surface::of(self)) } else { None }),
            pointer: RefCell::new(ev.clone()),
            proposed: Cell::new(None),
            follower: RefCell::new(None),
            edge: RefCell::new(None),
            listeners: RefCell::new(Vec::new()),
            scroll: Cell::new(None),
            long_press: Cell::new(None),
        });
        if at_once {
            session.mark_edge();
        }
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
        let listeners = vec![
            on("pointermove", |session, ev| session.moved(ev)),
            on("pointerup", |session, _| session.release()),
            on("pointercancel", |session, _| session.cancel()),
            // La page perd le focus : elle pourrait ne jamais voir le relâchement.
            listen::<Event>(&window, "blur", false, move |_| blurred.cancel()),
            listen::<KeyboardEvent>(&window, "keydown", true, move |ev| {
                if ev.key() == "Escape" && !escaped.finished.get() {
                    ev.stop_propagation();
                    escaped.cancel();
                }
            }),
        ];
        *session.listeners.borrow_mut() = listeners;
        // Un relâchement hors de la fenêtre reste ainsi visible.
        let _ = origin.set_pointer_capture(same);
        if is_touch {
            let held = Rc::clone(&session);
            let delay = Duration::from_millis(self.rules.activation.get_untracked().touch_delay as u64);
            let press = move || {
                if !held.finished.get() {
                    untrack(|| {
                        held.activate();
                        held.advance();
                    });
                }
            };
            session.long_press.set(set_timeout_with_handle(press, delay).ok());
        }
        self.gestures.session.set_value(Some(SendWrapper::new(session)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arret_aux_voisins() {
        let span = |from: i64, to: i64| MomentRange::new(Moment::from_millis(from), Moment::from_millis(to));
        let others = [span(0, 10), span(30, 40), span(15, 25)];
        let clamp = |kind, range| clamped(kind, range, span(14, 20), &others);
        assert_eq!(clamp(Kind::Move, span(5, 11)), span(10, 16));
        assert_eq!(clamp(Kind::Move, span(28, 34)), span(24, 30));
        assert_eq!(clamp(Kind::ResizeStart, span(2, 20)), span(10, 20));
        assert_eq!(clamp(Kind::ResizeEnd, span(14, 50)), span(14, 30));
        let tight = clamped(Kind::Move, span(12, 34), span(12, 20), &[span(0, 10), span(25, 40)]);
        assert_eq!(tight, span(10, 32), "trop longue pour l'espace : calée sur le début");
    }
}
