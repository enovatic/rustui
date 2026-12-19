//! Cases à cocher, interrupteurs, boutons radio et bascules.

use super::generated::{ToggleSize, ToggleVariant, toggle_variants};
use super::misc::Orientation;
use crate::behavior::*;
use crate::forward::forward_attrs;
use crate::icons::{Icon, lucide};
use crate::{As, cn};
use leptos::context::Provider;
use leptos::prelude::*;
use leptos::web_sys::{KeyboardEvent, MouseEvent, PointerEvent};

fn modifiers(ev: &MouseEvent) -> (bool, bool, bool, bool) {
    (ev.shift_key(), ev.ctrl_key(), ev.alt_key(), ev.meta_key())
}

fn hidden_style(name: &MaybeProp<String>) -> &'static str {
    if name.get_untracked().is_some() { VISUALLY_HIDDEN_INPUT } else { VISUALLY_HIDDEN }
}

/// Taille d'un interrupteur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SwitchSize {
    #[default]
    Default,
    Sm,
}

impl SwitchSize {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
        }
    }
}

/// État commun à la case à cocher et à l'interrupteur : un contrôle visible doublé d'un champ natif masqué.
#[derive(Clone, Copy)]
struct Check {
    state: Controlled<bool>,
    disabled: Signal<bool>,
    read_only: bool,
    control: ElementSlot,
    input: ElementSlot,
}

impl Check {
    /// Un contrôle désactivé ne prend pas le focus au clic.
    fn pointerdown(self, ev: PointerEvent) {
        if self.disabled.get_untracked() {
            ev.prevent_default();
        }
    }

    fn click(self, ev: MouseEvent) {
        ev.prevent_default();
        if !self.disabled.get_untracked() && !self.read_only {
            press(self.input, modifiers(&ev));
        }
    }

    fn changed(self) {
        let Some(input) = self.input.input() else { return };
        if !self.read_only {
            self.state.set(input.checked());
        }
        // Si l'appelant a refusé le changement, le champ natif revient à la valeur imposée.
        let expected = self.state.get_untracked();
        if input.checked() != expected {
            input.set_checked(expected);
        }
    }

    fn focus(self) {
        if let Some(control) = self.control.get() {
            let _ = control.focus();
        }
    }

    fn keydown(self, ev: KeyboardEvent, submits: bool) {
        if self.disabled.get_untracked() || ev.target() != ev.current_target() {
            return;
        }
        match ev.key().as_str() {
            " " => ev.prevent_default(),
            "Enter" => {
                ev.prevent_default();
                if submits { submit_form(self.input) } else { press(self.input, Default::default()) }
            }
            _ => {}
        }
    }

    fn keyup(self, ev: KeyboardEvent) {
        if ev.key() == " " && ev.target() == ev.current_target() && !self.disabled.get_untracked() && !self.read_only {
            press(self.input, Default::default());
        }
    }
}

#[component]
pub fn Checkbox(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Identifiant du champ, à reprendre dans le `html_for` du libellé.
    #[prop(into, optional)]
    id: MaybeProp<String>,
    /// État imposé. Sans cette prop, la case gère son état elle-même.
    #[prop(into, optional)]
    checked: MaybeProp<bool>,
    #[prop(optional)] default_checked: bool,
    #[prop(into, optional)] on_checked_change: Option<Callback<bool>>,
    #[prop(into, optional)] indeterminate: MaybeProp<bool>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] read_only: bool,
    #[prop(optional)] required: bool,
    /// Nom envoyé avec le formulaire.
    #[prop(into, optional)]
    name: MaybeProp<String>,
    #[prop(into, optional)] value: MaybeProp<String>,
    /// Nom donné à la case dans un composant composé.
    #[prop(default = "checkbox")]
    data_slot: &'static str,
) -> impl IntoView {
    let check = Check {
        state: Controlled::new(move || checked.get(), default_checked, on_checked_change),
        disabled: Signal::derive(move || disabled.get().unwrap_or(false)),
        read_only,
        control: ElementSlot::new(),
        input: ElementSlot::new(),
    };
    let on = Signal::derive(move || check.state.get());
    let mixed = Signal::derive(move || indeterminate.get().unwrap_or(false));
    let off = check.disabled;
    let indicator = ElementSlot::new();
    let presence = Presence::new(Signal::derive(move || on.get() || mixed.get()), indicator);
    let labelled = labelled_by(check.input, id);
    let control_id = auto_id(MaybeProp::default());
    Effect::new(move |_| {
        let mixed = mixed.get();
        // Le navigateur efface cet état à chaque clic : il faut le reposer quand la valeur change.
        on.track();
        if let Some(input) = check.input.input() {
            input.set_indeterminate(mixed);
        }
    });
    let is_checked = move || flag(on.get() && !mixed.get());
    let is_unchecked = move || flag(!on.get() && !mixed.get());
    forward_attrs(check.control, move |attrs| {
        view! {
            <span
                role="checkbox"
                data-slot=data_slot
                id=move || control_id.get()
                tabindex=move || if off.get() { "-1" } else { "0" }
                aria-checked=move || if mixed.get() { "mixed" } else if on.get() { "true" } else { "false" }
                aria-disabled=move || off.get().then_some("true")
                aria-readonly=read_only.then_some("true")
                aria-required=required.then_some("true")
                aria-labelledby=move || labelled.get()
                data-checked=is_checked
                data-unchecked=is_unchecked
                data-indeterminate=move || flag(mixed.get())
                data-disabled=move || flag(off.get())
                data-readonly=flag(read_only)
                data-required=flag(required)
                class=move || {
                    cn!(
                        "cn-checkbox peer relative shrink-0 outline-none after:absolute after:-inset-x-3 after:-inset-y-2 disabled:cursor-not-allowed disabled:opacity-50",
                        class.get().unwrap_or_default()
                    )
                }
                on:pointerdown=move |ev| check.pointerdown(ev)
                on:click=move |ev| check.click(ev)
                on:keydown=move |ev| check.keydown(ev, true)
                on:keyup=move |ev| check.keyup(ev)
                {..attrs}
                {..check.control.capture()}
            >
                {move || {
                    presence
                        .mounted
                        .get()
                        .then(|| {
                            view! {
                                <span
                                    data-slot="checkbox-indicator"
                                    data-checked=is_checked
                                    data-unchecked=is_unchecked
                                    data-indeterminate=move || flag(mixed.get())
                                    data-disabled=move || flag(off.get())
                                    data-readonly=flag(read_only)
                                    data-required=flag(required)
                                    data-starting-style=move || presence.starting()
                                    data-ending-style=move || presence.ending()
                                    class="cn-checkbox-indicator grid place-content-center text-current transition-none"
                                    {..indicator.capture()}
                                >
                                    <Icon icon=lucide::CHECK_ICON />
                                </span>
                            }
                        })
                }}
            </span>
            <input
                type="checkbox"
                aria-hidden="true"
                tabindex="-1"
                id=move || id.get()
                name=move || name.get()
                value=move || value.get()
                required=required
                disabled=move || off.get()
                checked=on.get_untracked()
                prop:checked=move || on.get()
                style=hidden_style(&name)
                on:change=move |_| check.changed()
                on:focus=move |_| check.focus()
                {..check.input.capture()}
            />
        }
        .into_any()
    })
}

#[component]
pub fn Switch(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Identifiant du champ, à reprendre dans le `html_for` du libellé.
    #[prop(into, optional)]
    id: MaybeProp<String>,
    #[prop(into, optional)] size: MaybeProp<SwitchSize>,
    /// État imposé. Sans cette prop, l'interrupteur gère son état lui-même.
    #[prop(into, optional)]
    checked: MaybeProp<bool>,
    #[prop(optional)] default_checked: bool,
    #[prop(into, optional)] on_checked_change: Option<Callback<bool>>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] read_only: bool,
    #[prop(optional)] required: bool,
    /// Nom envoyé avec le formulaire.
    #[prop(into, optional)]
    name: MaybeProp<String>,
    #[prop(into, optional)] value: MaybeProp<String>,
) -> impl IntoView {
    let check = Check {
        state: Controlled::new(move || checked.get(), default_checked, on_checked_change),
        disabled: Signal::derive(move || disabled.get().unwrap_or(false)),
        read_only,
        control: ElementSlot::new(),
        input: ElementSlot::new(),
    };
    let on = Signal::derive(move || check.state.get());
    let off = check.disabled;
    let id = auto_id(id);
    let labelled = labelled_by(check.input, MaybeProp::derive(move || id.get()));
    let control_id = auto_id(MaybeProp::default());
    forward_attrs(check.control, move |attrs| {
        view! {
            <span
                role="switch"
                data-slot="switch"
                data-size=move || size.get().unwrap_or_default().as_str()
                id=move || control_id.get()
                tabindex=move || if off.get() { "-1" } else { "0" }
                aria-checked=move || if on.get() { "true" } else { "false" }
                aria-disabled=move || off.get().then_some("true")
                aria-readonly=read_only.then_some("true")
                aria-required=required.then_some("true")
                aria-labelledby=move || labelled.get()
                data-checked=move || flag(on.get())
                data-unchecked=move || flag(!on.get())
                data-disabled=move || flag(off.get())
                data-readonly=flag(read_only)
                data-required=flag(required)
                class=move || {
                    cn!(
                        "cn-switch peer group/switch relative inline-flex items-center transition-all outline-none after:absolute after:-inset-x-3 after:-inset-y-2 data-disabled:cursor-not-allowed data-disabled:opacity-50",
                        class.get().unwrap_or_default()
                    )
                }
                on:pointerdown=move |ev| check.pointerdown(ev)
                on:click=move |ev| check.click(ev)
                on:keydown=move |ev| check.keydown(ev, false)
                on:keyup=move |ev| check.keyup(ev)
                {..attrs}
                {..check.control.capture()}
            >
                <span
                    data-slot="switch-thumb"
                    data-checked=move || flag(on.get())
                    data-unchecked=move || flag(!on.get())
                    data-disabled=move || flag(off.get())
                    data-readonly=flag(read_only)
                    data-required=flag(required)
                    class="cn-switch-thumb pointer-events-none block ring-0 transition-transform"
                ></span>
            </span>
            <input
                type="checkbox"
                aria-hidden="true"
                tabindex="-1"
                id=move || id.get()
                name=move || name.get()
                value=move || value.get()
                required=required
                disabled=move || off.get()
                checked=on.get_untracked()
                prop:checked=move || on.get()
                style=hidden_style(&name)
                on:change=move |_| check.changed()
                on:focus=move |_| check.focus()
                {..check.input.capture()}
            />
        }
        .into_any()
    })
}

#[derive(Clone, Copy)]
struct RadioContext {
    value: Controlled<Option<String>>,
    disabled: Signal<bool>,
    required: bool,
    name: MaybeProp<String>,
    roving: Roving,
    /// Une flèche vient d'être pressée : l'élément qui reçoit le focus devient la sélection.
    by_arrow: StoredValue<bool>,
}

#[component]
pub fn RadioGroup(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Valeur imposée. Sans cette prop, le groupe gère son état lui-même.
    #[prop(into, optional)]
    value: MaybeProp<String>,
    #[prop(into, optional)] default_value: Option<String>,
    #[prop(into, optional)] on_value_change: Option<Callback<String>>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] required: bool,
    /// Nom envoyé avec le formulaire.
    #[prop(into, optional)]
    name: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let context = RadioContext {
        value: Controlled::optional(value, default_value, on_value_change),
        disabled: Signal::derive(move || disabled.get().unwrap_or(false)),
        required,
        name,
        roving: Roving::new(false, true),
        by_arrow: StoredValue::new(false),
    };
    let view = view! {
        <div
            role="radiogroup"
            data-slot="radio-group"
            aria-disabled=move || context.disabled.get().then_some("true")
            aria-required=required.then_some("true")
            data-disabled=move || flag(context.disabled.get())
            data-required=flag(required)
            class=move || cn!("cn-radio-group w-full", class.get().unwrap_or_default())
            on:keydown=move |ev| {
                if ev.key().starts_with("Arrow") {
                    context.by_arrow.set_value(true);
                }
                context.roving.keydown(&ev, Axis::Both, true);
            }
        >
            <Provider value=context>{children.map(|c| c())}</Provider>
        </div>
    };
    context.roving.start_on_active();
    view
}

#[component]
pub fn RadioGroupItem(
    /// Valeur choisie quand ce bouton est coché.
    #[prop(into)]
    value: String,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Identifiant du champ, à reprendre dans le `html_for` du libellé.
    #[prop(into, optional)]
    id: MaybeProp<String>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
) -> impl IntoView {
    let group = expect_context::<RadioContext>();
    let (control, input, indicator) = (ElementSlot::new(), ElementSlot::new(), ElementSlot::new());
    let member = group.roving.items.join(control, value.clone());
    let off = Signal::derive(move || group.disabled.get() || disabled.get().unwrap_or(false));
    let own = value.clone();
    let on = Signal::derive(move || group.value.get().as_deref() == Some(own.as_str()));
    let presence = Presence::new(on, indicator);
    let labelled = labelled_by(input, id);
    let control_id = auto_id(MaybeProp::default());
    let required = group.required;
    let chosen = value.clone();
    let changed = move || {
        if !off.get_untracked() {
            group.value.set(Some(chosen.clone()));
        }
        if let Some(input) = input.input()
            && input.checked() != on.get_untracked()
        {
            input.set_checked(on.get_untracked());
        }
    };
    forward_attrs(control, move |attrs| {
        view! {
            <span
                role="radio"
                data-slot="radio-group-item"
                id=move || control_id.get()
                tabindex=move || group.roving.tabindex(member)
                aria-checked=move || if on.get() { "true" } else { "false" }
                aria-disabled=move || off.get().then_some("true")
                aria-required=required.then_some("true")
                aria-labelledby=move || labelled.get()
                data-composite-item-active=move || flag(on.get())
                data-checked=move || flag(on.get())
                data-unchecked=move || flag(!on.get())
                data-disabled=move || flag(off.get())
                data-required=flag(required)
                class=move || {
                    cn!(
                        "cn-radio-group-item group/radio-group-item peer relative aspect-square shrink-0 border outline-none after:absolute after:-inset-x-3 after:-inset-y-2 disabled:cursor-not-allowed disabled:opacity-50",
                        class.get().unwrap_or_default()
                    )
                }
                on:pointerdown=move |ev: PointerEvent| {
                    if off.get_untracked() {
                        ev.prevent_default();
                    }
                }
                on:click=move |ev: MouseEvent| {
                    ev.prevent_default();
                    if !off.get_untracked() {
                        press(input, modifiers(&ev));
                    }
                }
                on:keydown=move |ev| {
                    match ev.key().as_str() {
                        "Enter" => ev.prevent_default(),
                        " " if ev.target() == ev.current_target() => {
                            ev.prevent_default();
                            if !off.get_untracked() {
                                press(input, Default::default());
                            }
                        }
                        _ => {}
                    }
                }
                on:focus=move |_| {
                    group.roving.on_focus(member);
                    if group.by_arrow.get_value() && !off.get_untracked() {
                        press(input, Default::default());
                        group.by_arrow.set_value(false);
                    }
                }
                {..attrs}
                {..control.capture()}
            >
                {move || {
                    presence
                        .mounted
                        .get()
                        .then(|| {
                            view! {
                                <span
                                    data-slot="radio-group-indicator"
                                    data-checked=move || flag(on.get())
                                    data-unchecked=move || flag(!on.get())
                                    data-disabled=move || flag(off.get())
                                    data-required=flag(required)
                                    data-starting-style=move || presence.starting()
                                    data-ending-style=move || presence.ending()
                                    class="cn-radio-group-indicator"
                                    {..indicator.capture()}
                                >
                                    <span class="cn-radio-group-indicator-icon"></span>
                                </span>
                            }
                        })
                }}
            </span>
            <input
                type="radio"
                aria-hidden="true"
                tabindex="-1"
                id=move || id.get()
                name=move || group.name.get()
                value=value
                required=required
                disabled=move || off.get()
                checked=on.get_untracked()
                prop:checked=move || on.get()
                style=hidden_style(&group.name)
                on:change=move |_| changed()
                on:focus=move |_| {
                    if let Some(control) = control.get() {
                        let _ = control.focus();
                    }
                }
                {..input.capture()}
            />
        }
        .into_any()
    })
}

#[component]
pub fn Toggle(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] variant: MaybeProp<ToggleVariant>,
    #[prop(into, optional)] size: MaybeProp<ToggleSize>,
    /// État imposé. Sans cette prop, la bascule gère son état elle-même.
    #[prop(into, optional)]
    pressed: MaybeProp<bool>,
    #[prop(optional)] default_pressed: bool,
    #[prop(into, optional)] on_pressed_change: Option<Callback<bool>>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let state = Controlled::new(move || pressed.get(), default_pressed, on_pressed_change);
    let off = move || disabled.get().unwrap_or(false);
    view! {
        <button
            type="button"
            data-slot="toggle"
            tabindex="0"
            aria-pressed=move || if state.get() { "true" } else { "false" }
            data-pressed=move || flag(state.get())
            data-disabled=move || flag(off())
            disabled=off
            class=move || cn!(toggle_variants(variant.get(), size.get()), class.get().unwrap_or_default())
            on:click=move |_| state.set(!state.get_untracked())
        >
            {children.map(|c| c())}
        </button>
    }
}

/// Bascule à passer à la prop `render` d'un autre composant. Elle gère elle-même son état.
pub fn toggle_as(variant: ToggleVariant, size: ToggleSize) -> As {
    let pressed = RwSignal::new(false);
    As::button()
        .base(Signal::stored(toggle_variants(Some(variant), Some(size))))
        .attr("type", "button")
        .attr("tabindex", "0")
        .attrs([
            ("aria-pressed", Signal::derive(move || Some(pressed.get().to_string()))),
            ("data-pressed", Signal::derive(move || pressed.get().then(String::new))),
        ])
        .on_click(move || pressed.update(|on| *on = !*on))
}

#[derive(Clone, Copy)]
struct ToggleGroupContext {
    value: Controlled<Vec<String>>,
    multiple: bool,
    disabled: Signal<bool>,
    variant: MaybeProp<ToggleVariant>,
    size: MaybeProp<ToggleSize>,
    spacing: Signal<f64>,
    roving: Roving,
}

#[component]
pub fn ToggleGroup(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] variant: MaybeProp<ToggleVariant>,
    #[prop(into, optional)] size: MaybeProp<ToggleSize>,
    /// Espace entre les boutons, en unités de l'échelle Tailwind. À 0, ils sont accolés.
    #[prop(into, default = 2.0.into())]
    spacing: Signal<f64>,
    #[prop(into, optional)] orientation: MaybeProp<Orientation>,
    /// Autorise plusieurs boutons actifs à la fois.
    #[prop(optional)]
    multiple: bool,
    /// Valeurs imposées. Sans cette prop, le groupe gère son état lui-même.
    #[prop(into, optional)]
    value: MaybeProp<Vec<String>>,
    #[prop(into, optional)] default_value: Values,
    #[prop(into, optional)] on_value_change: Option<Callback<Vec<String>>>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let context = ToggleGroupContext {
        value: Controlled::new(move || value.get(), default_value.0, on_value_change),
        multiple,
        disabled: Signal::derive(move || disabled.get().unwrap_or(false)),
        variant,
        size,
        spacing,
        roving: Roving::new(true, true),
    };
    let axis = move || orientation.get().unwrap_or_default();
    let view = view! {
        <div
            role="group"
            data-slot="toggle-group"
            data-variant=move || variant.get().map(|v| v.as_str())
            data-size=move || size.get().map(|v| v.as_str())
            data-spacing=move || spacing.get().to_string()
            data-orientation=move || axis().as_str()
            aria-orientation="horizontal"
            data-multiple=flag(multiple)
            data-disabled=move || flag(context.disabled.get())
            style=move || format!("--gap:{}", spacing.get())
            class=move || {
                cn!(
                    "cn-toggle-group group/toggle-group flex w-fit flex-row items-center gap-[--spacing(var(--gap))] data-vertical:flex-col data-vertical:items-stretch",
                    class.get().unwrap_or_default()
                )
            }
            on:keydown=move |ev| {
                // Comme l'original, qui ne transmet pas l'axe au groupe : les flèches restent horizontales.
                context.roving.keydown(&ev, Axis::Horizontal, false);
            }
        >
            <Provider value=context>{children.map(|c| c())}</Provider>
        </div>
    };
    context.roving.start_on_active();
    view
}

#[component]
pub fn ToggleGroupItem(
    #[prop(into)] value: String,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] variant: MaybeProp<ToggleVariant>,
    #[prop(into, optional)] size: MaybeProp<ToggleSize>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let group = expect_context::<ToggleGroupContext>();
    let slot = ElementSlot::new();
    let member = group.roving.items.join(slot, value.clone());
    let variant = move || group.variant.get().or(variant.get()).unwrap_or_default();
    let size = move || group.size.get().or(size.get()).unwrap_or_default();
    let off = move || group.disabled.get() || disabled.get().unwrap_or(false);
    let own = value.clone();
    let pressed = Signal::derive(move || group.value.get().contains(&own));
    let toggle = move || {
        if untrack(off) {
            return;
        }
        let next = !pressed.get_untracked();
        let mut values = if group.multiple { group.value.get_untracked() } else { Vec::new() };
        if next {
            values.push(value.clone());
        } else {
            values.retain(|v| *v != value);
        }
        group.value.set(values);
    };
    view! {
        <button
            type="button"
            data-slot="toggle-group-item"
            data-variant=move || variant().as_str()
            data-size=move || size().as_str()
            data-spacing=move || group.spacing.get().to_string()
            tabindex=move || group.roving.tabindex(member)
            aria-pressed=move || if pressed.get() { "true" } else { "false" }
            aria-disabled=move || if off() { "true" } else { "false" }
            data-pressed=move || flag(pressed.get())
            data-disabled=move || flag(off())
            class=move || {
                cn!(
                    "cn-toggle-group-item shrink-0 focus:z-10 focus-visible:z-10 group-data-horizontal/toggle-group:data-[spacing=0]:data-[variant=outline]:border-l-0 group-data-vertical/toggle-group:data-[spacing=0]:data-[variant=outline]:border-t-0 group-data-horizontal/toggle-group:data-[spacing=0]:data-[variant=outline]:first:border-l group-data-vertical/toggle-group:data-[spacing=0]:data-[variant=outline]:first:border-t",
                    toggle_variants(Some(variant()), Some(size())),
                    class.get().unwrap_or_default()
                )
            }
            on:click=move |_| toggle()
            on:focus=move |_| group.roving.on_focus(member)
            on:keydown=move |ev| space_clicks(&ev)
            on:keyup=move |ev| swallow_space(&ev)
            {..slot.capture()}
        >
            {children.map(|c| c())}
        </button>
    }
}
