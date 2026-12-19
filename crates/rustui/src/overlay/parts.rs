//! Morceaux communs aux familles de surfaces : déclencheur, bouton de fermeture, titre et description.

use super::Slot;
use super::dom::{Frame, focus, html, neighbour_of, prop, set_style};
use super::popup::{Change, Popup, Reason, focus_guard, from_surface_outside, give_focus, inner_backdrop};
use super::position::{Align, Options, Position, Side};
use crate::behavior::{auto_id, flag, is_disabled};
use crate::{As, cn};
use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, FocusEvent, HtmlElement, MouseEvent};

pub(crate) type Text = Signal<Option<String>>;

/// Attribut présent sans valeur quand la condition est vraie.
pub(crate) fn mark(on: impl Fn() -> bool + Send + Sync + 'static) -> Text {
    Signal::derive(move || on().then(String::new))
}

pub(crate) fn truth(on: impl Fn() -> bool + Send + Sync + 'static) -> Text {
    Signal::derive(move || Some(on().to_string()))
}

pub(crate) fn fixed(value: &str) -> Text {
    Signal::stored(Some(value.to_string()))
}

/// Faux dans le HTML du serveur, vrai dès que la page est vivante : Base UI n'écrit certains attributs qu'à ce moment.
pub(crate) fn live() -> ReadSignal<bool> {
    let (live, set_live) = signal(false);
    Effect::new(move |_| set_live.set(true));
    live
}

pub(crate) fn own_class(class: MaybeProp<String>) -> Signal<String> {
    Signal::derive(move || class.get().unwrap_or_default())
}

/// `class` fusionnée avec les classes du composant.
pub(crate) fn merged(base: &'static str, class: MaybeProp<String>) -> Signal<String> {
    Signal::derive(move || cn!(base, class.get().unwrap_or_default()))
}

/// Attributs d'un bouton, natif ou imité.
pub(crate) fn as_button(render: As, disabled: Signal<bool>) -> As {
    let native = render.is_native_button();
    let only = |on: bool, value: Text| if on { value } else { Signal::stored(None) };
    let idle = Signal::derive(move || Some(if disabled.get() && !native { "-1" } else { "0" }.to_string()));
    render
        .attrs([
            ("type", only(native, fixed("button"))),
            ("role", only(!native, fixed("button"))),
            ("tabindex", idle),
            ("data-disabled", mark(move || disabled.get())),
            ("disabled", only(native, mark(move || disabled.get()))),
            ("aria-disabled", only(!native, Signal::derive(move || disabled.get().then(|| "true".to_string())))),
        ])
        .keyboard_click()
}

/// Retient l'élément comme déclencheur de la surface et signale son état d'ouverture.
pub(crate) fn as_trigger(popup: Popup, render: As, has_popup: &'static str) -> As {
    let id = auto_id(MaybeProp::default());
    let live = live();
    let known = move || has_popup != "menu" || live.get();
    render
        .attrs([
            ("id", id),
            ("aria-haspopup", fixed(has_popup)),
            ("aria-expanded", Signal::derive(move || known().then(|| popup.open.get().to_string()))),
            ("aria-controls", popup.controls()),
            ("data-popup-open", mark(move || popup.open.get())),
        ])
        .with(popup.trigger.capture())
}

pub(crate) fn is_touch(ev: &MouseEvent) -> bool {
    prop(ev, "pointerType").as_string().as_deref() == Some("touch")
}

pub(crate) fn is_off(ev: &MouseEvent) -> bool {
    ev.current_target().and_then(|t| t.dyn_into::<Element>().ok()).is_some_and(|el| is_disabled(&el))
}

/// Ouvre ou ferme au clic. Avec `stick`, une surface ouverte par survol reste ouverte au premier clic.
pub(crate) fn toggle_on_click(popup: Popup, ev: &MouseEvent, stick: bool) {
    let open = popup.is_open();
    if !open {
        popup.touch.set(is_touch(ev));
    }
    let opened_by = popup.opened_by.get_value();
    let sticky = stick && !matches!(opened_by.as_str(), "" | "click" | "mousedown" | "keydown" | "keyup");
    popup.set(!open || sticky, Change::from(Reason::Press, ev));
}

/// Bascule dès l'appui, sans attendre le clic.
#[derive(Clone, Copy)]
pub(crate) struct QuickToggle {
    popup: Popup,
    /// Type du pointeur en cours d'appui ; vide au clavier.
    pub pointer: StoredValue<String>,
    frame: Frame,
}

impl QuickToggle {
    pub fn new(popup: Popup) -> Self {
        Self { popup, pointer: StoredValue::new(String::new()), frame: Frame::new() }
    }

    /// État demandé. Une surface ouverte autrement que par `closing` reste ouverte.
    fn next(self, closing: &[&str]) -> bool {
        !self.popup.is_open() || !self.popup.opened_by.with_value(|by| by.is_empty() || closing.contains(&by.as_str()))
    }

    pub fn down(self, ev: &MouseEvent) {
        if ev.button() == 0 {
            let (next, change) = (self.next(&["click", "mousedown"]), Change::from(Reason::Press, ev));
            self.frame.request(move || self.popup.set(next, change));
        }
    }

    pub fn click(self, ev: &MouseEvent) {
        if !self.popup.is_open() {
            self.popup.touch.set(is_touch(ev));
        }
        let pressed = self.pointer.try_update_value(std::mem::take).is_some_and(|kind| !kind.is_empty());
        if !pressed {
            let next = self.next(&["click", "mousedown", "keydown", "keyup"]);
            self.popup.set(next, Change::from(Reason::Press, ev));
        }
    }
}

/// Bouton qui ferme la surface.
pub(crate) fn as_close(popup: Popup, render: As) -> As {
    as_button(render, Signal::stored(false)).on(ev::click, move |ev: MouseEvent| {
        if popup.is_open() {
            popup.set(false, Change::from(Reason::Close, &ev));
        }
    })
}

// ------------------------------------------------------------------ surface placée près d'une ancre

/// Emplacement demandé par les props d'un contenu flottant.
#[derive(Clone, Copy)]
pub(crate) struct Place {
    pub side: Signal<Side>,
    pub align: Signal<Align>,
    pub side_offset: Signal<f64>,
    pub align_offset: Signal<f64>,
}

impl Place {
    pub fn options(self) -> Options {
        Options {
            side: self.side.get(),
            align: self.align.get(),
            side_offset: self.side_offset.get(),
            align_offset: self.align_offset.get(),
            ..Options::default()
        }
    }
}

/// Élément placé par rapport à l'ancre, qui contient la surface.
pub(crate) fn positioner(popup: Popup, position: Position, class: &'static str, content: AnyView) -> AnyView {
    popup.still_while_starting(popup.floating);
    Effect::new(move |_| {
        let open = popup.open.get();
        if let Some(el) = popup.floating.get() {
            set_style(&el, "pointer-events", (!open).then_some("none"));
        }
    });
    view! {
        <div
            {..popup.floating.capture()}
            role="presentation"
            data-open=move || flag(popup.open.get())
            data-closed=move || flag(!popup.open.get())
            data-side=move || position.side_name()
            data-align=move || position.align.get().as_str()
            data-anchor-hidden=move || flag(position.hidden.get())
            data-nested=flag(popup.nested)
            data-instant=move || popup.instant.get()
            hidden=move || !popup.mounted.get()
            class=class
            style="position:fixed;left:0px;top:0px;opacity:0"
        >
            {content}
        </div>
    }
    .into_any()
}

/// Attributs communs aux surfaces placées près d'une ancre.
pub(crate) fn as_surface(popup: Popup, position: Position, render: As) -> As {
    popup.still_while_starting(popup.surface);
    render
        .attrs([
            ("tabindex", fixed("-1")),
            ("data-base-ui-focusable", fixed("")),
            ("data-open", mark(move || popup.open.get())),
            ("data-closed", mark(move || !popup.open.get())),
            ("data-side", Signal::derive(move || Some(position.side_name().to_string()))),
            ("data-align", Signal::derive(move || Some(position.align.get().as_str().to_string()))),
            ("data-instant", Signal::derive(move || popup.instant.get().map(str::to_string))),
            ("data-nested", mark(move || popup.nested)),
            ("data-starting-style", mark(move || popup.is_starting().is_some())),
            ("data-ending-style", mark(move || popup.is_ending().is_some())),
        ])
        .with(popup.surface.capture())
}

/// Encadre un déclencheur de sentinelles tant que sa surface est présente : Tab passe alors par la surface.
pub(crate) fn guarded_trigger(popup: Popup, guarded: Signal<bool>, trigger: AnyView) -> AnyView {
    let guards = popup.guards;
    let leave = move |ev: &FocusEvent| popup.set(false, Change::from(Reason::FocusOut, ev));
    // À la fermeture, les sentinelles du portail ne comptent plus, même si elles n'ont pas encore quitté le document.
    let gone = move || -> Vec<HtmlElement> {
        let outer = [guards.before_outside, guards.after_outside];
        if popup.is_open() { Vec::new() } else { outer.into_iter().filter_map(Slot::peek).collect() }
    };
    let before = move |ev: FocusEvent| {
        leave(&ev);
        give_focus(neighbour_of(guards.before_trigger.peek().as_ref(), -1, &gone()));
    };
    let after = move |ev: FocusEvent| {
        if from_surface_outside(popup, &ev) {
            give_focus(guards.before_inside.peek());
            return;
        }
        leave(&ev);
        let start = guards.after_trigger.peek().or_else(|| popup.trigger.peek());
        let mut next = neighbour_of(start.as_ref(), 1, &gone());
        while let Some(el) = next.clone().filter(|el| popup.floating.holds(Some(el))) {
            next = neighbour_of(Some(&el), 1, &gone());
            if next.as_ref() == Some(&el) {
                break;
            }
        }
        if let Some(el) = next {
            focus(&el, false);
        }
    };
    let shown = Memo::new(move |_| guarded.get());
    view! {
        {move || shown.get().then(|| focus_guard(None, guards.before_trigger, before))}
        {trigger}
        {move || shown.get().then(|| focus_guard(None, guards.after_trigger, after))}
    }
    .into_any()
}

/// Surface modale : bloque la page, en laissant passer les clics sur `hole`, que la surface suit dans la page.
pub(crate) fn modal_backdrop(
    popup: Popup,
    position: Position,
    modal: Signal<bool>,
    slot: Slot,
    hole: Option<Slot>,
) -> AnyView {
    let shown = Memo::new(move |_| modal.get());
    (move || shown.get().then(|| inner_backdrop(popup, slot, hole.map(|hole| (hole, position))))).into_any()
}

/// Bloque le défilement derrière une surface modale. Ouverte au doigt, elle ne le fait que si elle occupe la largeur.
pub(crate) fn lock_behind(popup: Popup, modal: Signal<bool>) {
    popup.lock_scroll(move || {
        let wanted = modal.get() && popup.open.get();
        let covers = || {
            let width = popup.floating.get().map_or(0, |el| el.offset_width());
            width > 0 && width >= html().client_width() - 20
        };
        wanted && (!popup.touch.get() || covers())
    });
}

/// Identifiant d'un titre ou d'une description, signalé à la surface tant que l'élément existe.
pub(crate) fn describes(target: RwSignal<Option<String>>) -> Text {
    let id = auto_id(MaybeProp::default());
    Effect::new(move |_| target.set(id.get()));
    on_cleanup(move || {
        target.try_set(None);
    });
    id
}
