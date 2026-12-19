//! Barre de navigation : une seule surface, partagée par tous les déclencheurs, dont la taille et la position suivent
//! le contenu affiché. Portage de `NavigationMenu` de Base UI 1.5 (MIT).

use super::Slot;
use super::dom::{
    Frame, Timer, active_element, cleanup, contains, disable_focus_inside, enable_focus_inside, focus, from_outside,
    hold, listen, neighbour, node_of, set_style,
};
use super::hover::{Hover, HoverOptions, after, hover};
use super::popup::{Change, Popup, Reason, focus_guard, give_focus};
use super::position::{css_size, viewport_rect};
use super::{Dismiss, Press, dismiss};
use crate::behavior::{Axis, Controlled, Phase, Roving, after_animations_settle, auto_id, space_clicks, swallow_space};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::prelude::Closure;
use leptos::web_sys::{
    Event, FocusEvent, HtmlElement, KeyboardEvent, MouseEvent, MutationObserver, MutationObserverInit, PointerEvent,
    ResizeObserver,
};

/// Durée pendant laquelle un clic confirme une ouverture au survol au lieu de refermer.
const PATIENT_CLICK: f64 = 500.0;
/// Durée pendant laquelle la surface suit la fenêtre redimensionnée sans animation.
const STILL_AFTER_RESIZE: f64 = 100.0;

type Choice = Option<String>;

#[derive(Clone, Copy)]
pub(crate) struct Navigation {
    /// Surface partagée ; son déclencheur est celui du contenu affiché.
    pub popup: Popup,
    pub value: Controlled<Choice>,
    pub viewport: Slot,
    pub viewport_id: Signal<Option<String>>,
    /// Côté vers lequel on vient de passer d'un déclencheur à l'autre.
    pub direction: RwSignal<Option<&'static str>>,
    pub roving: Roving,
    pub root: Slot,
    pub list: Slot,
    /// Déclencheur sous lequel la surface est placée : il ne change qu'une fois le nouveau contenu mesuré.
    pub anchor: Slot,
    pub vertical: bool,
    /// Contenu affiché, dont la taille commande celle de la surface.
    content: Slot,
    /// Déclencheur ouvert, vu par ses propres gestionnaires.
    active: StoredValue<Option<Popup>>,
    sizes: Sizes,
    parent: StoredValue<Option<Navigation>>,
    delays: (f64, f64),
}

pub(crate) struct Settings {
    pub value: Option<Signal<Choice>>,
    pub default_value: Choice,
    pub on_value_change: Option<Callback<Choice>>,
    pub delay: f64,
    pub close_delay: f64,
    pub vertical: bool,
}

impl Navigation {
    pub fn new(settings: Settings) -> Self {
        let Settings { value, default_value, on_value_change, delay, close_delay, vertical } = settings;
        let parent = use_context::<Navigation>();
        // `Controlled` distingue « non imposé » de « imposé et fermé ».
        let value = Controlled::new(move || value.map(|v| v.get()), default_value, on_value_change);
        // Passer d'un contenu à l'autre ne rouvre pas la surface.
        let open = Memo::new(move |_| value.get().is_some());
        let popup = Popup::new(Controlled::new(move || Some(open.get()), false, None));
        let nav = Self {
            popup,
            value,
            viewport: Slot::new(),
            viewport_id: auto_id(MaybeProp::default()),
            direction: RwSignal::new(None),
            roving: Roving::new(false, true).without_loop(),
            root: Slot::new(),
            list: Slot::new(),
            anchor: Slot::new(),
            vertical,
            content: Slot::new(),
            active: StoredValue::new(None),
            sizes: Sizes::new(popup),
            parent: StoredValue::new(parent),
            delays: (delay, close_delay),
        };
        // Une fermeture demandée à la surface passe par le déclencheur ouvert.
        popup.gate.set_value(Some(Callback::new(move |(open, change): (bool, Change)| {
            if !open {
                match nav.active.get_value() {
                    Some(view) => view.set(false, change),
                    None => nav.choose(None, change.reason),
                }
            }
            false
        })));
        let accepts = Callback::new(move |ev: super::Outside| !nav.list.holds(node_of(ev.target()).as_ref()));
        let press = Press::Intentional;
        dismiss(popup, Dismiss { mouse: press, touch: press, accepts: Some(accepts), outside: true });
        nav.follow_sizes();
        nav.follow_removal();
        nav.follow_window();
        nav.follow_tab_order();
        nav
    }

    pub fn nested(self) -> bool {
        self.parent.with_value(Option::is_some)
    }

    pub fn axis(self) -> Axis {
        if self.vertical { Axis::Vertical } else { Axis::Horizontal }
    }

    /// Affiche un autre contenu, ou ferme la surface.
    pub fn choose(self, next: Choice, reason: Reason) {
        let closing = next.is_none();
        if closing {
            self.popup.reason.set(Some(reason));
            self.direction.set(None);
            self.active.set_value(None);
            self.sizes.freeze();
        }
        if next != self.value.get_untracked() {
            self.sizes.forget_frames();
            if !closing && !self.popup.is_open() {
                // Rouverte avant d'avoir disparu, la surface repart de sa taille actuelle.
                let size = self.popup.surface.peek().map(|el| css_size(&el));
                self.sizes.pending.set_value(size.map(|(width, height, _)| (width, height)));
            }
            self.value.set(next);
        }
        if closing
            && reason == Reason::Item
            && let Some(parent) = self.parent.get_value()
        {
            parent.choose(None, reason);
        }
    }

    /// Le focus quitte-t-il à la fois la barre, la surface et ce qui en est ouvert ?
    pub fn leaves(self, ev: &FocusEvent) -> bool {
        let related = node_of(ev.related_target());
        let within = |slot: Slot| slot.holds(related.as_ref());
        let current = node_of(ev.current_target());
        self.popup.floating.peek().is_some()
            && self.popup.surface.peek().is_some()
            && !self.popup.surface.holds(current.as_ref())
            && !within(self.popup.surface)
            && !within(self.root)
            && !self.popup.descendants(true).iter().any(|p| within(p.floating))
    }

    pub fn close_if_left(self, ev: &FocusEvent) {
        if self.leaves(ev) {
            self.choose(None, Reason::FocusOut);
        }
    }

    pub fn show_content(self, el: HtmlElement) {
        self.content.set(Some(el));
    }

    // -------------------------------------------------------------- suivi

    /// Mesure le contenu à l'ouverture, à chaque changement de déclencheur et quand il change de lui-même.
    fn follow_sizes(self) {
        let (popup, sizes) = (self.popup, self.sizes);
        let shown = Memo::new(move |_| self.content.get().is_some());
        Effect::new(move |_| {
            let phase = popup.phase.get();
            let ready = popup.open.get() && popup.surface.get().is_some() && shown.get();
            if !ready || phase == Some(Phase::Ending) || sizes.pending.with_value(Option::is_some) {
                return;
            }
            let nested =
                || self.content.peek().and_then(|el| el.query_selector("[data-nested]").ok().flatten()).is_some();
            if phase == Some(Phase::Starting) && nested() {
                // Un menu imbriqué n'affiche son propre contenu qu'ensuite.
                sizes.size.request(move || sizes.sync());
                return;
            }
            if !sizes.skip.try_update_value(std::mem::take).unwrap_or(false) {
                sizes.measure_and_resize();
            }
        });
        Effect::new(move |_| {
            self.content.get();
            if let Some(from) = sizes.pending.try_update_value(Option::take).flatten() {
                sizes.resize(from, false);
                self.anchor.set(popup.trigger.peek());
            }
        });
        Effect::new(move |_| {
            let trigger = popup.trigger.get();
            if sizes.pending.with_value(Option::is_none) {
                self.anchor.set(trigger);
            }
        });
        Effect::new(move |_| {
            let (Some(content), Some(surface)) = (self.content.get(), popup.surface.get()) else { return };
            if !popup.open.get() {
                return;
            }
            let callback = Closure::<dyn FnMut()>::new(move || {
                let starting = popup.phase.get_untracked() == Some(Phase::Starting);
                if starting || surface.has_attribute("data-starting-style") {
                    sizes.sync();
                } else {
                    sizes.content_changed();
                }
            });
            let Ok(observer) = MutationObserver::new(callback.as_ref().unchecked_ref()) else { return };
            let options = MutationObserverInit::new();
            options.set_child_list(true);
            options.set_subtree(true);
            options.set_character_data(true);
            options.set_attributes(true);
            options.set_attribute_filter(&js_sys::Array::of1(&"hidden".into()));
            let _ = observer.observe_with_options(&content, &options);
            cleanup(move || {
                observer.disconnect();
                drop(callback);
            });
        });
        Effect::new(move |_| {
            let Some(surface) = popup.surface.get() else { return };
            let watched = surface.clone();
            let callback = Closure::<dyn FnMut()>::new(move || sizes.last.set_value(offset_size(&watched)));
            let Ok(observer) = ResizeObserver::new(callback.as_ref().unchecked_ref()) else { return };
            observer.observe(&surface);
            cleanup(move || {
                observer.disconnect();
                drop(callback);
            });
        });
        Effect::new(move |_| {
            if !popup.open.get() {
                sizes.forget_frames();
                sizes.window.cancel();
                sizes.pending.set_value(None);
                sizes.skip.set_value(false);
            }
        });
    }

    /// Une fois la surface retirée, le focus qu'elle contenait revient au déclencheur.
    fn follow_removal(self) {
        let popup = self.popup;
        Effect::new(move |before: Option<bool>| {
            let mounted = popup.mounted.get();
            if before != Some(true) || mounted {
                return mounted;
            }
            let reason = popup.reason.get_untracked();
            let left = matches!(reason, Some(Reason::Hover | Reason::Outside | Reason::FocusOut));
            let active = active_element();
            let lost = active.as_ref().is_none_or(|el| el.tag_name() == "BODY" || popup.surface.holds(Some(el)));
            if !left
                && lost
                && let Some(trigger) = popup.trigger.peek()
            {
                focus(&trigger, true);
            }
            popup.reason.set(None);
            self.direction.set(None);
            self.content.set(None);
            self.sizes.last.set_value((0.0, 0.0));
            mounted
        });
    }

    fn follow_window(self) {
        let (popup, sizes) = (self.popup, self.sizes);
        let still = Timer::new();
        Effect::new(move |_| {
            if !popup.open.get() || popup.floating.get().is_none() {
                return;
            }
            hold(listen::<Event>(&window(), "resize", false, move |_| {
                popup.instant.set(Some(""));
                still.start(STILL_AFTER_RESIZE, move || popup.instant.set(None));
                sizes.window.request(move || sizes.sync());
            }));
        });
    }

    /// Le contenu ne fait partie de l'ordre de Tab que pendant qu'il a le focus.
    fn follow_tab_order(self) {
        Effect::new(move |_| {
            let Some(positioner) = self.popup.floating.get() else { return };
            for name in ["focusin", "focusout"] {
                let inside = positioner.clone();
                hold(listen::<FocusEvent>(&positioner, name, true, move |ev| {
                    if !from_outside(ev.related_target(), Some(&inside)) {
                        return;
                    }
                    if name == "focusin" { enable_focus_inside(&inside) } else { disable_focus_inside(&inside) }
                }));
            }
        });
    }

    // -------------------------------------------------------------- sentinelles

    /// Entourent le déclencheur ouvert : Tab entre alors dans la surface, rendue ailleurs dans la page.
    pub fn outer_guards(self) -> AnyView {
        let popup = self.popup;
        let guards = popup.guards;
        let before = move |ev: FocusEvent| {
            if from_surface(popup, &ev) {
                give_focus(neighbour(-1).or_else(|| popup.trigger.peek()));
            } else {
                give_focus(guards.before_inside.peek());
            }
        };
        let after = move |ev: FocusEvent| {
            if !from_surface(popup, &ev) {
                give_focus(guards.after_inside.peek().or_else(|| popup.trigger.peek()));
                return;
            }
            let next = neighbour(1).or_else(|| popup.trigger.peek());
            give_focus(next.clone());
            if !self.root.holds(next.as_deref().map(AsRef::as_ref)) {
                self.choose(None, Reason::FocusOut);
            }
        };
        view! {
            {focus_guard(None, guards.before_outside, before)}
            <span
                aria-owns=move || self.viewport_id.get()
                style="clip-path:inset(50%);position:fixed;top:0;left:0"
            ></span>
            {focus_guard(None, guards.after_outside, after)}
        }
        .into_any()
    }

    /// Entourent le contenu dans la surface.
    pub fn inner_guard(self, last: bool) -> AnyView {
        let popup = self.popup;
        let guards = popup.guards;
        let (slot, across) = if last {
            (guards.after_inside, guards.after_outside)
        } else {
            (guards.before_inside, guards.before_outside)
        };
        let on_focus = move |ev: FocusEvent| {
            if from_surface(popup, &ev) {
                give_focus(across.peek());
            } else {
                give_focus(neighbour(if last { -1 } else { 1 }));
            }
        };
        focus_guard(None, slot, on_focus)
    }
}

/// Le focus vient-il de l'intérieur de la surface ?
fn from_surface(popup: Popup, ev: &FocusEvent) -> bool {
    popup.floating.peek().is_some_and(|floating| !from_outside(ev.related_target(), Some(&floating)))
}

// ------------------------------------------------------------------ déclencheur

#[derive(Clone, Copy)]
pub(crate) struct Trigger {
    nav: Navigation,
    view: Popup,
    hover: Hover,
    item: StoredValue<String>,
    pub element: Slot,
    pub active: Memo<bool>,
    disabled: Signal<bool>,
    pointer: StoredValue<String>,
    /// Un clic confirme l'ouverture au lieu de refermer.
    stick: StoredValue<bool>,
    patience: Timer,
    /// La dernière action vient du clavier : le contenu reçoit le focus à l'ouverture.
    by_key: StoredValue<bool>,
}

impl Trigger {
    pub fn new(nav: Navigation, item: String, disabled: Signal<bool>) -> Self {
        let item = StoredValue::new(item);
        let active = Memo::new(move |_| nav.value.get().is_some_and(|value| item.with_value(|item| *item == value)));
        let element = Slot::new();
        let request = StoredValue::new(None::<Callback<bool>>);
        let state = Controlled::new(
            move || Some(nav.popup.open.get()),
            false,
            Some(Callback::new(move |open: bool| {
                if let Some(request) = request.get_value() {
                    request.run(open);
                }
            })),
        );
        let view = nav.popup.seen_from(element, state);
        let (delay, close_delay) = nav.delays;
        let popup = nav.popup;
        let hover = hover(
            view,
            HoverOptions {
                // Surface encore présente : on passe d'un déclencheur à l'autre sans attendre.
                rest: Callback::new(move |()| {
                    let present = popup.mounted.get_untracked() && popup.floating.peek().is_some();
                    if present { 0.0 } else { delay }
                }),
                close: after(close_delay),
                leave: after(close_delay),
                block: true,
                surface: active.into(),
                scope: (!nav.nested()).then_some(nav.list),
                ..HoverOptions::default()
            },
        );
        let trigger = Self {
            nav,
            view,
            hover,
            item,
            element,
            active,
            disabled,
            pointer: StoredValue::new(String::new()),
            stick: StoredValue::new(true),
            patience: Timer::new(),
            by_key: StoredValue::new(false),
        };
        request.set_value(Some(Callback::new(move |open| trigger.request(open))));
        trigger.follow_state();
        trigger
    }

    fn follow_state(self) {
        let popup = self.nav.popup;
        let frame = Frame::new();
        Effect::new(move |_| {
            if self.active.get()
                && let Some(el) = self.element.get()
            {
                self.nav.active.set_value(Some(self.view));
                popup.trigger.set(Some(el));
            }
        });
        Effect::new(move |_| {
            frame.cancel();
            let ready = self.active.get() && popup.surface.get().is_some();
            if ready && self.by_key.try_update_value(std::mem::take) == Some(true) {
                frame.request(move || give_focus(popup.guards.before_outside.peek()));
            }
        });
        Effect::new(move |_| {
            if !popup.open.get() {
                self.patience.clear();
                self.pointer.set_value(String::new());
                self.view.opened_by.set_value(String::new());
                self.hover.cancel_timers();
            }
        });
    }

    fn touched(self) -> bool {
        self.pointer.with_value(|kind| kind == "touch")
    }

    /// Demande venue du survol, du clic, d'Échap ou d'un appui extérieur.
    fn request(self, open: bool) {
        let nav = self.nav;
        let value = nav.value.get_untracked();
        let reason = self.view.reason.get_untracked().unwrap_or(Reason::Other);
        let by_hover = reason == Reason::Hover;
        let ready = nav.popup.floating.peek().is_some() || value.is_none();
        if !ready || (by_hover && self.touched()) || (!open && value != Some(self.item.get_value())) {
            return;
        }
        if by_hover {
            self.stick.set_value(true);
            self.patience.start(PATIENT_CLICK, move || self.stick.set_value(false));
        }
        nav.choose(open.then(|| self.item.get_value()), reason);
        if !open {
            self.pointer.set_value(String::new());
        }
    }

    /// Passe au contenu de ce déclencheur si la surface est déjà ouverte, en gardant sa taille actuelle pour l'animer.
    fn activate(self, ev: &Event, value: Choice) {
        let (nav, popup) = (self.nav, self.nav.popup);
        let item = self.item.get_value();
        let (click, entering) = (ev.type_() == "click", ev.type_() == "mouseenter");
        let size = popup.surface.peek().filter(|_| popup.floating.peek().is_some()).map(|el| css_size(&el));
        if popup.mounted.get_untracked()
            && let (Some(from), Some(to)) = (popup.trigger.peek(), self.element.peek())
        {
            let (from, to) = (viewport_rect(&from), viewport_rect(&to));
            if nav.vertical && from.y != to.y {
                nav.direction.set(Some(if to.y > from.y { "down" } else { "up" }));
            } else if !nav.vertical && from.x != to.x {
                nav.direction.set(Some(if to.x > from.x { "right" } else { "left" }));
            }
        }
        // Un survol fait oublier le clic qui avait ouvert ce déclencheur : en le quittant, la surface se ferme.
        if !click && value.is_some() {
            self.view.opened_by.set_value(String::new());
        }
        if click || !self.touched() {
            if value.is_some() {
                nav.choose(Some(item.clone()), if entering { Reason::Hover } else { Reason::Press });
            }
            // Une barre imbriquée n'a pas de surface parente à protéger.
            if entering && !nav.nested() {
                self.hover.block();
            }
        }
        let Some((width, height, _)) = size else { return };
        let switches = value.is_some_and(|value| value != item);
        if !switches {
            nav.sizes.resize((width, height), false);
            return;
        }
        // Le nouveau contenu n'est pas encore dans la page.
        nav.sizes.pending.set_value(Some((width, height)));
        nav.sizes.skip.set_value(click || !self.touched());
    }

    pub fn entered(self, ev: &MouseEvent) {
        self.activate(ev, self.nav.value.get_untracked());
    }

    pub fn pointed(self, ev: &PointerEvent) {
        self.pointer.set_value(ev.pointer_type());
    }

    pub fn pressed(self, ev: &PointerEvent) {
        self.pointed(ev);
        self.hover.unblock();
    }

    pub fn moved(self) {
        self.by_key.set_value(false);
    }

    pub fn clicked(self, ev: &MouseEvent) {
        if self.disabled.get_untracked() {
            ev.prevent_default();
            return;
        }
        let value = self.nav.value.get_untracked();
        let was_active = self.active.get_untracked();
        self.activate(ev, value);
        let opened_by = self.view.opened_by.get_value();
        let confirms =
            self.stick.get_value() && !matches!(opened_by.as_str(), "" | "click" | "mousedown" | "keydown" | "keyup");
        self.view.set(!self.view.is_open() || !was_active || confirms, Change::from(Reason::Press, ev));
    }

    pub fn key_down(self, ev: &KeyboardEvent) {
        if self.disabled.get_untracked() {
            return;
        }
        self.by_key.set_value(true);
        let opens = if self.nav.vertical { "ArrowRight" } else { "ArrowDown" };
        if !self.nav.nested() && ev.key() == opens {
            let value = self.nav.value.get_untracked();
            self.nav.choose(Some(self.item.get_value()), Reason::Navigation);
            self.activate(ev, value);
            ev.prevent_default();
            ev.stop_propagation();
            return;
        }
        space_clicks(ev);
    }

    pub fn key_up(self, ev: &KeyboardEvent) {
        if !self.disabled.get_untracked() {
            swallow_space(ev);
        }
    }
}

// ------------------------------------------------------------------ taille de la surface

const SURFACE_SIZE: [&str; 2] = ["--popup-width", "--popup-height"];
const POSITIONER_SIZE: [&str; 2] = ["--positioner-width", "--positioner-height"];

type Size = (f64, f64);

/// Fait passer la surface d'une taille à l'autre, puis la laisse suivre son contenu.
#[derive(Clone, Copy)]
struct Sizes {
    popup: Popup,
    size: Frame,
    mutation: Frame,
    window: Frame,
    /// Dernière taille affichée.
    last: StoredValue<Size>,
    /// Taille de départ, en attendant que le nouveau contenu soit dans la page.
    pending: StoredValue<Option<Size>>,
    /// Le changement de déclencheur a déjà mesuré le contenu.
    skip: StoredValue<bool>,
    /// Un retour à la taille automatique prévu avant ce tour est abandonné.
    turn: StoredValue<u32>,
}

fn offset_size(el: &HtmlElement) -> Size {
    (f64::from(el.offset_width()), f64::from(el.offset_height()))
}

fn write(el: &HtmlElement, names: [&str; 2], size: Option<Size>) {
    let text = |value: f64| format!("{}px", super::dom::num(value));
    set_style(el, names[0], size.map(|s| text(s.0)).as_deref());
    set_style(el, names[1], size.map(|s| text(s.1)).as_deref());
}

impl Sizes {
    fn new(popup: Popup) -> Self {
        Self {
            popup,
            size: Frame::new(),
            mutation: Frame::new(),
            window: Frame::new(),
            last: StoredValue::new((0.0, 0.0)),
            pending: StoredValue::new(None),
            skip: StoredValue::new(false),
            turn: StoredValue::new(0),
        }
    }

    fn elements(self) -> Option<(HtmlElement, HtmlElement)> {
        Some((self.popup.surface.peek()?, self.popup.floating.peek()?))
    }

    fn forget_auto(self) {
        self.turn.update_value(|turn| *turn += 1);
    }

    fn forget_frames(self) {
        self.size.cancel();
        self.mutation.cancel();
        self.forget_auto();
    }

    fn auto(surface: &HtmlElement) {
        for name in SURFACE_SIZE {
            set_style(surface, name, Some("auto"));
        }
    }

    /// Taille naturelle du contenu, une fois les tailles imposées retirées.
    fn natural(surface: &HtmlElement, positioner: &HtmlElement) -> Size {
        write(surface, SURFACE_SIZE, None);
        write(positioner, POSITIONER_SIZE, None);
        let (width, height, _) = css_size(surface);
        (width, height)
    }

    fn auto_once_settled(self, surface: HtmlElement) {
        self.forget_auto();
        let turn = self.turn.get_value();
        let alive = move || self.turn.try_get_value() == Some(turn);
        after_animations_settle(surface.clone(), alive, move || Self::auto(&surface));
    }

    /// À la fermeture, la taille affichée est figée.
    fn freeze(self) {
        let Some((surface, positioner)) = self.elements() else { return };
        let (width, height, _) = css_size(&surface);
        if width != 0.0 && height != 0.0 {
            write(&surface, SURFACE_SIZE, Some((width, height)));
            write(&positioner, POSITIONER_SIZE, Some((width, height)));
        }
    }

    fn measure_and_resize(self) {
        if let Some(surface) = self.popup.surface.peek() {
            let (width, height, _) = css_size(&surface);
            self.resize((width, height), false);
        }
    }

    /// Anime la surface depuis `from` jusqu'à la taille de son contenu.
    fn resize(self, from: Size, with_positioner: bool) {
        let Some((surface, positioner)) = self.elements() else { return };
        self.forget_auto();
        let (natural, last) = (Self::natural(&surface, &positioner), self.last.get_value());
        let or = |value: f64, other: f64| if value == 0.0 { other } else { value };
        let target = (or(natural.0, last.0), or(natural.1, last.1));
        let from = if from.0 == 0.0 || from.1 == 0.0 { target } else { from };
        write(&surface, SURFACE_SIZE, Some(from));
        write(&positioner, POSITIONER_SIZE, Some(if with_positioner { from } else { target }));
        self.size.request(move || {
            if !self.popup.is_open() {
                return;
            }
            write(&surface, SURFACE_SIZE, Some(target));
            if with_positioner {
                write(&positioner, POSITIONER_SIZE, Some(target));
            }
            self.auto_once_settled(surface);
        });
    }

    /// Le contenu a changé de lui-même.
    fn content_changed(self) {
        let Some(surface) = self.popup.surface.peek() else { return };
        let style = surface.style();
        let fixed = |name: &&str| !matches!(super::dom::css(&style, name).as_str(), "" | "auto");
        if !SURFACE_SIZE.iter().all(fixed) {
            self.resize(self.last.get_value(), false);
            return;
        }
        let (shown, last) = (offset_size(&surface), self.last.get_value());
        let or = |value: f64, other: f64| if value == 0.0 { other } else { value };
        self.redirect((or(shown.0, last.0), or(shown.1, last.1)));
    }

    /// Le contenu change pendant une animation de taille : elle repart de la taille atteinte, une fois la page stable.
    fn redirect(self, from: Size) {
        let Some((surface, positioner)) = self.elements() else { return };
        self.forget_frames();
        if from.0 == 0.0 || from.1 == 0.0 {
            return;
        }
        let both = |surface: &HtmlElement, positioner: &HtmlElement, size: Size| {
            write(surface, SURFACE_SIZE, Some(size));
            write(positioner, POSITIONER_SIZE, Some(size));
        };
        both(&surface, &positioner, from);
        self.mutation.request(move || {
            self.mutation.request(move || {
                let natural = Self::natural(&surface, &positioner);
                let or = |value: f64, other: f64| if value == 0.0 { other } else { value };
                let target = (or(natural.0, from.0), or(natural.1, from.1));
                both(&surface, &positioner, from);
                self.size.request(move || {
                    if self.popup.is_open() {
                        both(&surface, &positioner, target);
                        self.auto_once_settled(surface);
                    }
                });
            });
        });
    }

    /// Adopte la taille du contenu sans animation.
    fn sync(self) {
        let Some((surface, positioner)) = self.elements() else { return };
        self.size.cancel();
        self.forget_auto();
        let size = Self::natural(&surface, &positioner);
        if size.0 == 0.0 || size.1 == 0.0 {
            return;
        }
        self.last.set_value(size);
        Self::auto(&surface);
        write(&positioner, POSITIONER_SIZE, Some(size));
    }
}

/// Le nœud est-il dans l'élément ?
pub(crate) fn holds(el: &HtmlElement, ev: &FocusEvent) -> bool {
    contains(Some(el), node_of(ev.related_target()).as_ref())
}
