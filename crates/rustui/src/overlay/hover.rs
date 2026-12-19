//! Ouverture au survol et au focus : délais, repos de la souris, couloir vers la surface.

use super::dom::{
    FOCUS_GUARD, Listener, Slot, Timer, active_element, body, contains, hold, listen, node_of, set_style, target_of,
};
use super::popup::{Change, Popup, Reason};
use super::position::{Side, viewport_rect};
use crate::behavior::Phase;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, Event, FocusEvent, HtmlElement, MouseEvent, PointerEvent};
use send_wrapper::SendWrapper;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};

pub(crate) type Delay = Callback<(), f64>;

#[derive(Clone, Copy)]
pub(crate) struct HoverOptions {
    pub enabled: Signal<bool>,
    /// Temps d'immobilité demandé avant l'ouverture.
    pub rest: Delay,
    /// Délai d'ouverture compté depuis l'entrée du pointeur.
    pub open: Delay,
    pub close: Delay,
    /// Délai de fermeture en quittant la surface elle-même.
    pub leave: Delay,
    /// Laisse le temps d'atteindre la surface en diagonale.
    pub corridor: bool,
    /// Rend le reste du menu insensible pendant ce trajet.
    pub block: bool,
    pub should_open: Option<Callback<(), bool>>,
    /// Compte aussi le premier mouvement, pour un déclencheur apparu sous le pointeur.
    pub first_move: bool,
    /// Suit aussi la sortie de la surface.
    pub surface: Signal<bool>,
    /// Élément rendu insensible pendant le trajet, à la place de la surface parente.
    pub scope: Option<Slot>,
}

pub(crate) fn after(ms: f64) -> Delay {
    Callback::new(move |()| ms)
}

impl Default for HoverOptions {
    fn default() -> Self {
        Self {
            enabled: Signal::stored(true),
            rest: after(0.0),
            open: after(0.0),
            close: after(0.0),
            leave: after(0.0),
            corridor: true,
            block: false,
            should_open: None,
            first_move: false,
            surface: Signal::stored(true),
            scope: None,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Hover {
    id: u32,
    popup: Popup,
    options: HoverOptions,
    pointer: StoredValue<String>,
    /// Un élément qui ouvre autre chose a été pressé dans la surface : elle ne se ferme plus au survol.
    interacted: StoredValue<bool>,
    /// Les mouvements ne comptent pas tant que le pointeur n'est pas entré de nouveau.
    still: StoredValue<bool>,
    resting: StoredValue<bool>,
    closed_by_hover: StoredValue<bool>,
    change: Timer,
    rest: Timer,
    track: StoredValue<Option<SendWrapper<Rc<Track>>>>,
    waiting: StoredValue<bool>,
    after_child: Timer,
}

/// Suivi du pointeur entre le déclencheur et la surface.
struct Track {
    x: f64,
    y: f64,
    side: Side,
    landed: Cell<bool>,
    last: Cell<Option<(f64, f64)>>,
    time: Cell<f64>,
    again: Timer,
    listener: RefCell<Option<Listener>>,
}

type Blocked = (HtmlElement, u32, [HtmlElement; 2]);

thread_local! {
    static BLOCKED: RefCell<Vec<Blocked>> = const { RefCell::new(Vec::new()) };
    static HOVERS: RefCell<Vec<Hover>> = const { RefCell::new(Vec::new()) };
}

pub(crate) fn hover(popup: Popup, options: HoverOptions) -> Hover {
    static NEXT: AtomicU32 = AtomicU32::new(1);
    let hover = Hover {
        id: NEXT.fetch_add(1, Ordering::Relaxed),
        popup,
        options,
        pointer: StoredValue::new(String::new()),
        interacted: StoredValue::new(false),
        still: StoredValue::new(true),
        resting: StoredValue::new(false),
        closed_by_hover: StoredValue::new(false),
        change: Timer::new(),
        rest: Timer::new(),
        track: StoredValue::new(None),
        waiting: StoredValue::new(false),
        after_child: Timer::new(),
    };
    popup.on_change(move |open, change| {
        if !options.enabled.get_untracked() {
            return;
        }
        hover.closed_by_hover.set_value(!open && change.reason == Reason::Hover);
        if !open {
            hover.stop_tracking();
            hover.cancel_timers();
            hover.still.set_value(true);
        }
    });
    Effect::new(move |_| {
        if !popup.open.get() {
            hover.pointer.set_value(String::new());
            hover.resting.set_value(false);
            hover.interacted.set_value(false);
            hover.unblock();
        }
    });
    Effect::new(move |_| hover.follow_trigger());
    Effect::new(move |_| hover.follow_surface());
    Effect::new(move |joined: Option<()>| {
        if joined.is_none() {
            HOVERS.with(|all| all.borrow_mut().push(hover));
        }
    });
    on_cleanup(move || {
        hover.unblock();
        let _ = HOVERS.try_with(|all| all.borrow_mut().retain(|h| h.id != hover.id));
    });
    hover
}

impl Hover {
    fn by_finger(self) -> bool {
        !matches!(self.pointer.get_value().as_str(), "" | "mouse" | "pen")
    }

    fn clicked_open(self) -> bool {
        self.interacted.get_value() || matches!(self.popup.opened_by.get_value().as_str(), "click" | "mousedown")
    }

    fn may_open(self) -> bool {
        self.options.should_open.is_none_or(|f| f.run(()))
    }

    /// Oublie toute ouverture en attente.
    pub fn cancel_timers(self) {
        self.change.clear();
        self.rest.clear();
        self.resting.set_value(false);
    }

    fn open_now(self, ev: &Event) {
        self.popup.set(true, Change::from(Reason::Hover, ev));
    }

    fn close_now(self, ev: &Event) {
        self.popup.set(false, Change::from(Reason::Hover, ev));
        announce_closed(self.popup);
    }

    fn close_after(self, delay: Delay, ev: &Event) {
        let ms = if self.by_finger() { 0.0 } else { delay.run(()) };
        if ms > 0.0 {
            let ev = ev.clone();
            self.change.start(ms, move || self.close_now(&ev));
        } else {
            self.change.clear();
            self.close_now(ev);
        }
    }

    // -------------------------------------------------------------- déclencheur

    fn follow_trigger(self) {
        let Some(trigger) = self.popup.trigger.get().filter(|_| self.options.enabled.get()) else { return };
        for name in ["pointerenter", "pointerdown"] {
            hold(listen::<PointerEvent>(&trigger, name, false, move |ev| self.pointer.set_value(ev.pointer_type())));
        }
        hold(listen::<MouseEvent>(&trigger, "mouseenter", false, move |ev| self.enter(&ev)));
        let first = Cell::new(self.options.first_move);
        hold(listen::<MouseEvent>(&trigger, "mousemove", false, move |ev| {
            if first.replace(false) {
                self.enter(&ev);
            }
            self.moved(&ev);
        }));
        hold(listen::<MouseEvent>(&trigger, "mouseleave", false, move |ev| self.leave(&ev)));
        super::dom::cleanup(move || self.stop_tracking());
    }

    fn enter(self, ev: &MouseEvent) {
        self.change.clear();
        self.still.set_value(false);
        if self.by_finger() {
            return;
        }
        let open = self.popup.is_open();
        let closing = !open && self.popup.phase.get_untracked() == Some(Phase::Ending);
        if closing && self.closed_by_hover.get_value() {
            if self.may_open() {
                self.open_now(ev);
            }
            return;
        }
        let (rest, delay) = (self.options.rest.run(()), self.options.open.run(()));
        if rest > 0.0 && delay == 0.0 {
            return;
        }
        if delay > 0.0 {
            let ev = ev.clone();
            self.change.start(delay, move || {
                if !open && self.may_open() {
                    self.open_now(&ev);
                }
            });
        } else if !open && self.may_open() {
            self.open_now(ev);
        }
    }

    /// Chaque mouvement repousse l'ouverture : elle attend que la souris se pose.
    fn moved(self, ev: &MouseEvent) {
        let rest = self.options.rest.run(());
        if self.by_finger() || self.popup.is_open() || rest == 0.0 {
            return;
        }
        let moved = f64::from(ev.movement_x()).powi(2) + f64::from(ev.movement_y()).powi(2);
        if self.resting.get_value() && moved < 2.0 {
            return;
        }
        self.resting.set_value(true);
        let ev = ev.clone();
        self.rest.start(rest, move || {
            self.resting.set_value(false);
            if !self.clicked_open() && !self.still.get_value() && !self.popup.is_open() && self.may_open() {
                self.open_now(&ev);
            }
        });
    }

    fn leave(self, ev: &MouseEvent) {
        if self.clicked_open() {
            self.unblock();
            return;
        }
        self.stop_tracking();
        self.rest.clear();
        self.resting.set_value(false);
        if self.options.corridor && self.popup.floating.peek().is_some() {
            if !self.popup.is_open() {
                self.change.clear();
            }
            self.start_tracking(ev);
            return;
        }
        let to_surface = self.popup.floating.holds(node_of(ev.related_target()).as_ref());
        if self.pointer.get_value() != "touch" || !to_surface {
            self.close_after(self.options.close, ev);
        }
    }

    // -------------------------------------------------------------- surface

    fn follow_surface(self) {
        const INTERACTIVE: &str = "button,a,[role=\"button\"],select,[tabindex]:not([tabindex=\"-1\"]),input:not([type='hidden']):not([disabled]),[contenteditable]:not([contenteditable='false']),textarea:not([disabled])";
        let popup = self.popup;
        let Some(floating) = popup.floating.get().filter(|_| self.options.surface.get()) else { return };
        let open = popup.open.get();
        let by_hover = {
            let kind = popup.opened_by.get_value();
            kind.contains("mouse") && kind != "mousedown"
        };
        if open && self.options.block && by_hover {
            self.block();
            super::dom::cleanup(move || self.unblock());
        }
        hold(listen::<MouseEvent>(&floating, "mouseenter", false, move |_| {
            self.change.clear();
            self.after_child.clear();
            self.waiting.set_value(false);
            self.unblock();
        }));
        hold(listen::<MouseEvent>(&floating, "mouseleave", false, move |ev| {
            if !popup.descendants(true).is_empty() {
                self.waiting.set_value(true);
                return;
            }
            if popup.trigger.holds(node_of(ev.related_target()).as_ref()) {
                return;
            }
            if let Some(track) = self.track.get_value() {
                self.track_move(&track, &ev);
                return;
            }
            self.unblock();
            if !self.clicked_open() {
                self.close_after(self.options.leave, &ev);
            }
        }));
        hold(listen::<PointerEvent>(&floating, "pointerdown", true, move |ev| {
            let target = target_of(&ev);
            let found = |selector: &str| target.as_ref().and_then(|t| t.closest(selector).ok().flatten()).is_some();
            self.interacted.set_value(found(INTERACTIVE) && found("[aria-haspopup]"));
        }));
    }

    // -------------------------------------------------------------- couloir

    fn start_tracking(self, ev: &MouseEvent) {
        let track = Rc::new(Track {
            x: f64::from(ev.client_x()),
            y: f64::from(ev.client_y()),
            side: self.popup.side.get_value(),
            landed: Cell::new(false),
            last: Cell::new(None),
            time: Cell::new(now()),
            again: self.after_child,
            listener: RefCell::new(None),
        });
        let weak = Rc::downgrade(&track);
        let listener = listen::<MouseEvent>(&document(), "mousemove", false, move |ev| {
            if let Some(track) = weak.upgrade() {
                self.track_move(&track, &ev);
            }
        });
        *track.listener.borrow_mut() = Some(listener);
        self.track.set_value(Some(SendWrapper::new(Rc::clone(&track))));
        self.track_move(&track, ev);
    }

    fn stop_tracking(self) {
        if let Some(track) = self.track.try_update_value(Option::take).flatten() {
            track.again.clear();
            // Retiré au prochain tour : l'écouteur peut être celui qui s'exécute.
            let listener = track.listener.borrow_mut().take();
            super::dom::microtask(move || drop(listener));
        }
    }

    fn end_tracking(self, ev: &MouseEvent) {
        if !self.popup.descendants(true).is_empty() {
            return;
        }
        self.unblock();
        self.stop_tracking();
        if self.options.enabled.get_untracked() && !self.clicked_open() {
            self.close_after(self.options.close, ev);
        }
    }

    fn track_move(self, track: &Rc<Track>, ev: &MouseEvent) {
        track.again.clear();
        let (Some(reference), Some(floating)) = (self.popup.trigger.peek(), self.popup.floating.peek()) else { return };
        let at = (f64::from(ev.client_x()), f64::from(ev.client_y()));
        let target = node_of(ev.target());
        let leaving = ev.type_() == "mouseleave";
        if contains(Some(&floating), target.as_ref()) {
            track.landed.set(true);
            if !leaving {
                return;
            }
        }
        if contains(Some(&reference), target.as_ref()) {
            track.landed.set(!leaving);
            if !leaving {
                return;
            }
        }
        if leaving && contains(Some(&floating), node_of(ev.related_target()).as_ref()) {
            return;
        }
        if !self.popup.descendants(true).is_empty() {
            return;
        }
        match path(track, at, &reference, &floating, leaving) {
            Path::Lost => self.end_tracking(ev),
            Path::Heading => {
                let ev = ev.clone();
                track.again.start(40.0, move || self.end_tracking(&ev));
            }
            Path::Safe => {}
        }
    }

    // -------------------------------------------------------------- menu insensible pendant le trajet

    pub fn block(self) {
        let (Some(trigger), Some(floating)) = (self.popup.trigger.peek(), self.popup.floating.peek()) else { return };
        if let Some(parent) = self.popup.parent.and_then(Popup::by_id).and_then(|p| p.floating.peek()) {
            set_style(&parent, "pointer-events", None);
        }
        let owner = || trigger.closest("[data-rootownerid]").ok().flatten()?.dyn_into::<HtmlElement>().ok();
        let scope = self.options.scope.and_then(Slot::peek).or_else(owner).unwrap_or_else(body);
        BLOCKED.with(|blocked| {
            let mut blocked = blocked.borrow_mut();
            blocked.retain(|entry| {
                let ours = entry.0 == scope || entry.1 == self.id;
                if ours {
                    release(entry);
                }
                !ours
            });
            set_style(&scope, "pointer-events", Some("none"));
            set_style(&trigger, "pointer-events", Some("auto"));
            set_style(&floating, "pointer-events", Some("auto"));
            blocked.push((scope, self.id, [trigger, floating]));
        });
    }

    pub fn unblock(self) {
        let _ = BLOCKED.try_with(|blocked| {
            blocked.borrow_mut().retain(|entry| {
                let ours = entry.1 == self.id;
                if ours {
                    release(entry);
                }
                !ours
            });
        });
    }
}

fn release((scope, _, touched): &Blocked) {
    for el in std::iter::once(scope).chain(touched) {
        set_style(el, "pointer-events", None);
    }
}

/// Une surface s'est fermée au survol : celles qui n'attendaient qu'elle se ferment à leur tour.
fn announce_closed(closed: Popup) {
    let others: Vec<Hover> =
        HOVERS.with(|all| all.borrow().iter().filter(|h| h.popup.id != closed.id).copied().collect());
    for hover in others.into_iter().filter(|h| h.waiting.try_get_value() == Some(true)) {
        if !hover.popup.descendants(true).is_empty() {
            continue;
        }
        hover.after_child.start(0.0, move || {
            hover.waiting.set_value(false);
            hover.popup.close(Reason::Hover);
            announce_closed(hover.popup);
        });
    }
}

fn now() -> f64 {
    window().performance().map_or(0.0, |p| p.now())
}

enum Path {
    /// Le pointeur est entre le déclencheur et la surface.
    Safe,
    /// Il se dirige vers la surface : à revérifier s'il s'arrête.
    Heading,
    Lost,
}

fn path(track: &Track, (px, py): (f64, f64), reference: &Element, floating: &Element, leaving: bool) -> Path {
    const BUFFER: f64 = 0.5;
    let (near, rect) = (viewport_rect(reference), viewport_rect(floating));
    let (x, y, side) = (track.x, track.y, track.side);
    let from_right = x > rect.right() - rect.width / 2.0;
    let from_bottom = y > rect.bottom() - rect.height / 2.0;
    let wider = rect.width > near.width;
    let taller = rect.height > near.height;
    let across = if wider { near } else { rect };
    let along = if taller { near } else { rect };
    let behind = match side {
        Side::Top => y >= near.bottom() - 1.0,
        Side::Bottom => y <= near.y + 1.0,
        Side::Left => x >= near.right() - 1.0,
        _ => x <= near.x + 1.0,
    };
    if behind {
        return Path::Lost;
    }
    let between = |x1: f64, y1: f64, x2: f64, y2: f64| {
        px >= x1.min(x2) && px <= x1.max(x2) && py >= y1.min(y2) && py <= y1.max(y2)
    };
    let in_trough = match side {
        Side::Top => between(across.x, near.y + 1.0, across.right(), rect.bottom() - 1.0),
        Side::Bottom => between(across.x, rect.y + 1.0, across.right(), near.bottom() - 1.0),
        Side::Left => between(rect.right() - 1.0, along.bottom(), near.x + 1.0, along.y),
        _ => between(near.right() - 1.0, along.bottom(), rect.x + 1.0, along.y),
    };
    if in_trough {
        return Path::Safe;
    }
    let over = px >= near.x && px <= near.right() && py >= near.y && py <= near.bottom();
    if (track.landed.get() && !over) || (!leaving && is_slow(track, px, py)) {
        return Path::Lost;
    }
    // Deux points de départ autour du pointeur, du côté par lequel il est sorti.
    let spread = |at: f64, large: bool, after: bool| {
        let by = if large { BUFFER / 2.0 } else { BUFFER * 4.0 };
        match (large, after) {
            (true, _) => (at + by, at - by),
            (false, true) => (at + by, at + by),
            (false, false) => (at - by, at - by),
        }
    };
    let inside = match side {
        Side::Top | Side::Bottom => {
            let (one, two) = spread(x, wider, from_right);
            let top = side == Side::Top;
            let start = if top { y + BUFFER + 1.0 } else { y - BUFFER };
            let (far, close) = if top { (rect.y, rect.bottom() - BUFFER) } else { (rect.bottom(), rect.y + BUFFER) };
            let left = if from_right || wider { close } else { far };
            let right = if from_right && !wider { far } else { close };
            in_quad((px, py), [(one, start), (two, start), (rect.x, left), (rect.right(), right)])
        }
        _ => {
            let (one, two) = spread(y, taller, from_bottom);
            let left = side == Side::Left;
            let start = if left { x + BUFFER + 1.0 } else { x - BUFFER };
            let (far, close) = if left { (rect.x, rect.right() - BUFFER) } else { (rect.right(), rect.x + BUFFER) };
            let top = if from_bottom || taller { close } else { far };
            let bottom = if from_bottom && !taller { far } else { close };
            let (first, last) = ((top, rect.y), (bottom, rect.bottom()));
            if left {
                in_quad((px, py), [first, last, (start, one), (start, two)])
            } else {
                in_quad((px, py), [(start, one), (start, two), first, last])
            }
        }
    };
    match (inside, track.landed.get()) {
        (false, _) => Path::Lost,
        (true, false) => Path::Heading,
        (true, true) => Path::Safe,
    }
}

fn is_slow(track: &Track, x: f64, y: f64) -> bool {
    const PIXELS_PER_MS: f64 = 0.1;
    let time = now();
    let elapsed = time - track.time.replace(time);
    let before = track.last.replace(Some((x, y)));
    match before {
        Some((from_x, from_y)) if elapsed != 0.0 => {
            (x - from_x).powi(2) + (y - from_y).powi(2) < (elapsed * PIXELS_PER_MS).powi(2)
        }
        _ => false,
    }
}

fn in_quad((x, y): (f64, f64), corners: [(f64, f64); 4]) -> bool {
    let crosses = |(xi, yi): (f64, f64), (xj, yj): (f64, f64)| {
        (yi >= y) != (yj >= y) && x <= (xj - xi) * (y - yi) / (yj - yi) + xi
    };
    (0..4).filter(|&i| crosses(corners[i], corners[(i + 1) % 4])).count() % 2 == 1
}

// ------------------------------------------------------------------ focus

/// Ouvre au focus clavier et ferme quand il part. Un appui ou Échap suspend l'ouverture jusqu'au prochain passage.
pub(crate) fn open_on_focus(
    popup: Popup,
    enabled: Signal<bool>,
    delay: f64,
    ignore: Option<Callback<SendWrapper<Event>, bool>>,
) {
    let blocked = StoredValue::new(false);
    let timer = Timer::new();
    popup.on_change(move |_, change| {
        if matches!(change.reason, Reason::Press | Reason::Escape) {
            blocked.set_value(true);
        }
    });
    Effect::new(move |_| {
        let Some(trigger) = popup.trigger.get().filter(|_| enabled.get()) else { return };
        hold(listen::<Event>(&window(), "blur", false, move |_| {
            if !popup.is_open() && popup.trigger.peek() == active_element() {
                blocked.set_value(true);
            }
        }));
        hold(listen::<MouseEvent>(&trigger, "mouseleave", false, move |_| blocked.set_value(false)));
        hold(listen::<FocusEvent>(&trigger, "focusin", false, move |ev| {
            let visible = target_of(&ev).is_none_or(|t| t.matches(":focus-visible").unwrap_or(true));
            let skipped = ignore.is_some_and(|f| f.run(SendWrapper::new(ev.clone().into())));
            if blocked.get_value() || !visible || skipped {
                return;
            }
            let open = move || {
                if !blocked.get_value() {
                    popup.set(true, Change::from(Reason::Focus, &ev));
                }
            };
            if delay > 0.0 { timer.start(delay, open) } else { open() }
        }));
        hold(listen::<FocusEvent>(&trigger, "focusout", false, move |ev| {
            blocked.set_value(false);
            let related = ev.related_target().and_then(|t| t.dyn_into::<Element>().ok());
            let to_guard = related.as_ref().is_some_and(|el| {
                el.has_attribute(FOCUS_GUARD) && el.get_attribute("data-type").as_deref() == Some("outside")
            });
            timer.start(0.0, move || {
                let active = active_element();
                let stayed = related.is_none() && active == popup.trigger.peek();
                if !stayed && !to_guard && !popup.holds(active.as_deref().map(AsRef::as_ref)) {
                    popup.set(false, Change::from(Reason::Focus, &ev));
                }
            });
        }));
    });
}
