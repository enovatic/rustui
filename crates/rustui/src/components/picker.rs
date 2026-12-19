//! Mécanique commune aux sélecteurs : champ de formulaire caché, réinitialisation, Tab dans le panneau.

use crate::overlay::dom::{Slot, Timer, active_element, current_of, hold, listen, query_all, target_of};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Event, HtmlElement, HtmlInputElement, KeyboardEvent};

/// Ce que le formulaire lit d'un sélecteur.
pub(super) struct FormField {
    pub data_slot: &'static str,
    pub name: MaybeProp<String>,
    pub form: MaybeProp<String>,
    /// Valeur envoyée, vide si rien n'est choisi.
    pub value: Signal<String>,
    pub required: Signal<bool>,
    pub disabled: Signal<bool>,
}

/// Champ invisible qui porte la valeur dans le formulaire.
///
/// `target` donne le contrôle visible qui reçoit le focus quand le formulaire refuse une valeur vide.
pub(super) fn form_field(
    slot: Slot,
    field: FormField,
    target: impl Fn() -> Option<HtmlElement> + 'static,
) -> impl IntoView {
    let FormField { data_slot, name, form, value, required, disabled } = field;
    // Le formulaire donne le focus à un champ refusé : il revient au contrôle visible.
    let hand_over = move |_| match target() {
        Some(target) => drop(target.focus()),
        None => drop(active_element().map(|el| el.blur())),
    };
    view! {
        <input
            {..slot.capture()}
            type="text"
            name=move || name.get()
            form=move || form.get()
            required=move || required.get()
            disabled=move || disabled.get()
            value=move || value.get()
            prop:value=move || value.get()
            tabindex="-1"
            aria-hidden="true"
            data-slot=data_slot
            on:focus=hand_over
            class="pointer-events-none absolute size-px max-w-px opacity-0"
        />
    }
}

/// Appelle `restore` quand le formulaire du champ est réinitialisé, sauf si un autre écouteur l'annule.
pub(super) fn on_form_reset(field: Slot, restore: impl Fn() + Clone + 'static) {
    let later = Timer::new();
    Effect::new(move |_| {
        let Some(el) = field.get() else { return };
        let restore = restore.clone();
        hold(listen(&el.get_root_node(), "reset", true, move |ev: Event| {
            let form =
                field.peek().and_then(|el| el.dyn_into::<HtmlInputElement>().ok()).and_then(|input| input.form());
            if !form.is_some_and(|form| target_of(&ev).as_ref() == Some(form.as_ref())) {
                return;
            }
            let restore = restore.clone();
            later.start(0.0, move || {
                if !ev.default_prevented() {
                    restore();
                }
            });
        }));
    });
}

/// Signale aux enfants qu'ils sont dans le panneau flottant : il porte déjà le nom du sélecteur.
#[derive(Clone, Copy)]
pub(super) struct InPopup;

const TABBABLE: &str = "button:not(:disabled), [href], input:not(:disabled), select:not(:disabled), textarea:not(:disabled), [tabindex]:not([tabindex=\"-1\"])";

/// Tab tourne à l'intérieur du panneau.
pub(super) fn cycle_tab(ev: &KeyboardEvent) {
    if ev.default_prevented() || ev.key() != "Tab" || ev.alt_key() || ev.ctrl_key() || ev.meta_key() {
        return;
    }
    let Some(popup) = current_of(ev) else { return };
    let items = query_all(&popup, TABBABLE);
    let active = document().active_element();
    let (Some(first), Some(last)) = (items.first(), items.last()) else { return };
    let (edge, next) = if ev.shift_key() { (first, last) } else { (last, first) };
    if active.as_ref() == Some(edge.as_ref()) {
        ev.prevent_default();
        let _ = next.focus();
    }
}
