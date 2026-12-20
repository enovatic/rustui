//! Déclencheurs, panneau et pied.

use super::time::{TimeFilter, TimeInputOptions};
use super::{
    TimePickerColumns, TimePickerGranularity, TimePickerHourCycle, TimePickerPeriod, TimePickerPeriodPosition,
    TimePickerTime, ctx, parse_time_input,
};
use crate::behavior::{ElementSlot, flag};
use crate::components::button::{Button, InputGroupAddon, input_group_button_as};
use crate::components::field::InputGroupInput;
use crate::components::generated::{
    ButtonSize, ButtonVariant, InputGroup, InputGroupAddonAlign, InputGroupButtonSize, button_variants,
};
use crate::components::picker::{InPopup, cycle_tab};
use crate::components::popover::{PopoverContent, PopoverTrigger};
use crate::forward::forward_attrs;
use crate::icons::{Icon, lucide};
use crate::overlay::dom::focus;
use crate::overlay::{Align, Side};
use crate::{As, cn};
use leptos::attr::custom::custom_attribute;
use leptos::context::Provider;
use leptos::prelude::*;
use leptos::web_sys::{KeyboardEvent, MouseEvent};

/// La valeur en texte, ou le texte de remplacement. Pour composer son propre bouton.
#[component]
pub fn TimePickerValue(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] placeholder: MaybeProp<String>,
) -> impl IntoView {
    let ctx = ctx();
    let empty = move || placeholder.get().unwrap_or_else(|| ctx.labels().placeholder.to_string());
    view! {
        <span
            id=move || ctx.id_of("value")
            data-slot="time-picker-value"
            data-placeholder=move || flag(ctx.time.read().is_none())
            class=move || cn!("truncate", class.get().unwrap_or_default())
        >
            {move || ctx.time.get().map_or_else(empty, |time| ctx.format(time))}
        </span>
    }
}

/// `normal-case` et `tracking-normal` annulent les capitales du style sera : le bouton se lit comme un champ.
const TRIGGER_CLASS: &str =
    "justify-between font-normal normal-case tracking-normal tabular-nums data-placeholder:text-muted-foreground";

/// Bouton qui ouvre le sélecteur. Les enfants remplacent la valeur et l'horloge.
#[component]
pub fn TimePickerTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = ButtonVariant::Outline.into())] variant: Signal<ButtonVariant>,
    #[prop(into, optional)] size: MaybeProp<ButtonSize>,
    #[prop(into, optional)] placeholder: MaybeProp<String>,
    /// Nom du bouton. Par défaut, celui du sélecteur.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    /// Identifiant du libellé. Par défaut, celui du sélecteur.
    #[prop(into, optional)]
    labelled_by: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = ctx();
    let invalid = move |value: &'static str| Signal::derive(move || ctx.invalid.get().then(|| value.to_string()));
    let render = As::button()
        .slot("time-picker-trigger")
        .base(Signal::derive(move || button_variants(Some(variant.get()), size.get()).to_string()))
        .class(Signal::stored(TRIGGER_CLASS.to_string()))
        .attrs([
            ("id", ctx.id),
            ("aria-label", Signal::derive(move || label.get().or_else(|| ctx.label.get()))),
            ("aria-describedby", Signal::derive(move || ctx.described_by.get())),
            // Le libellé, puis la valeur : un libellé seul la remplacerait.
            (
                "aria-labelledby",
                Signal::derive(move || {
                    let by = labelled_by.get().or_else(|| ctx.labelled_by.get())?;
                    Some(format!("{by} {}", ctx.id_of("value")?))
                }),
            ),
            ("aria-invalid", invalid("true")),
            ("data-invalid", invalid("")),
            ("data-placeholder", Signal::derive(move || ctx.time.read().is_none().then(String::new))),
        ])
        .with(ctx.focus_target.capture());
    view! {
        <PopoverTrigger class=class disabled=ctx.disabled render=render>
            {match children {
                Some(children) => children(),
                None => {
                    view! {
                        <TimePickerValue placeholder=placeholder />
                        <span data-icon="inline-end" aria-hidden="true" class="text-muted-foreground flex">
                            <Icon icon=lucide::CLOCK_ICON />
                        </span>
                    }
                        .into_any()
                }
            }}
        </PopoverTrigger>
    }
}

/// Champ où écrire l'heure, avec un bouton à horloge qui ouvre le sélecteur.
///
/// Le texte est lu à la sortie du champ et sur Entrée, puis ramené à l'heure possible la plus proche. Les flèches haut et bas
/// passent à l'heure possible voisine, Alt+Flèche bas ouvre le panneau. Les attributs `attr:` et `on:` vont au champ.
#[component]
pub fn TimePickerInput(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Par défaut, un masque : `--:--`.
    #[prop(into, optional)]
    placeholder: MaybeProp<String>,
) -> impl IntoView {
    let ctx = ctx();
    let field = ElementSlot::new();
    // `None` tant que le champ montre la valeur, et non une saisie en cours.
    let text = RwSignal::new(None::<String>);
    let current = Memo::new(move |_| ctx.time.get().map(|time| ctx.format(time)).unwrap_or_default());
    let shown = move || text.get().unwrap_or_else(|| current.get());
    let mask = move || match (ctx.hour_cycle.get(), ctx.period_position.get(), ctx.granularity.get()) {
        (TimePickerHourCycle::H12, TimePickerPeriodPosition::Start, _) => "-- --:--",
        (TimePickerHourCycle::H12, TimePickerPeriodPosition::End, _) => "--:-- --",
        (_, _, TimePickerGranularity::Second) => "--:--:--",
        _ => "--:--",
    };
    let parse = move |source: &str| {
        let labels = ctx.labels();
        let hour_cycle = ctx.hour_cycle.get_untracked();
        let options = TimeInputOptions { hour_cycle, am: labels.am, pm: labels.pm, ..TimeInputOptions::default() };
        if hour_cycle == TimePickerHourCycle::H24 {
            return parse_time_input(source, options);
        }
        // Sans AM ni PM, celui qui est à l'écran l'emporte, sauf si seule l'autre moitié du jour convient.
        let on_screen = ctx.time.get_untracked().or_else(|| ctx.first_enabled.get_untracked());
        let period = on_screen.map_or(TimePickerPeriod::Am, TimePickerTime::period);
        let other = if period == TimePickerPeriod::Am { TimePickerPeriod::Pm } else { TimePickerPeriod::Am };
        let here = parse_time_input(source, TimeInputOptions { period, ..options });
        let there = parse_time_input(source, TimeInputOptions { period: other, ..options });
        let in_window = |time: Option<TimePickerTime>| {
            time.is_some_and(|time| ctx.grid.with_untracked(|grid| grid.in_window(time)))
        };
        if here.is_some() && there.is_some() && !in_window(here) && in_window(there) { there } else { here }
    };
    let read = move || {
        // Le navigateur annonce aussi la perte du focus d'un champ qu'on vient de supprimer avec son panneau.
        let Some(typed) = text.try_get_untracked().flatten() else { return };
        text.set(None);
        if typed.trim().is_empty() {
            return ctx.commit(None);
        }
        // Un format sur mesure ne se relit pas forcément : un texte inchangé n'est pas une saisie.
        if typed == current.get_untracked() {
            return;
        }
        let Some(mut time) = parse(&typed) else { return };
        let granularity = ctx.granularity.get_untracked();
        if granularity == TimePickerGranularity::Hour {
            time.minute = 0;
        }
        if granularity != TimePickerGranularity::Second {
            time.second = 0;
        }
        let next = untrack(|| ctx.grid.with(|grid| grid.nearest(time, TimeFilter::default())));
        if next.is_some() {
            ctx.commit(next);
        }
    };
    let step = move |direction: i64| {
        let typed = text.get_untracked().as_deref().and_then(parse);
        let next = untrack(|| {
            ctx.grid.with(|grid| match typed.or_else(|| ctx.time.get()) {
                Some(from) => grid.step(from, direction),
                None if direction == 1 => ctx.first_enabled.get(),
                None => grid.walk(grid.size() - 1, -1, true),
            })
        });
        text.set(None);
        if next.is_some() {
            ctx.commit(next);
        }
    };
    let on_key = move |ev: KeyboardEvent| {
        if ev.default_prevented() {
            return;
        }
        match ev.key().as_str() {
            "Enter" => read(),
            "Escape" if text.read_untracked().is_some() => {
                ev.prevent_default();
                text.set(None);
            }
            "ArrowDown" if ev.alt_key() => {
                ev.prevent_default();
                read();
                ctx.set_open(true);
            }
            key @ ("ArrowUp" | "ArrowDown") if !ev.alt_key() && !ctx.read_only.get_untracked() => {
                ev.prevent_default();
                step(if key == "ArrowUp" { 1 } else { -1 });
            }
            _ => {}
        }
    };
    let clock = input_group_button_as(ButtonVariant::Ghost, InputGroupButtonSize::IconXs)
        .slot("time-picker-input-trigger")
        .attr("aria-label", ctx.labels().open_picker);
    forward_attrs(field, move |attrs| {
        let input = view! {
            <InputGroupInput
                attr:id=move || ctx.id.get()
                attr:value=shown
                prop:value=shown
                attr:placeholder=move || placeholder.get().unwrap_or_else(|| mask().to_string())
                disabled=ctx.disabled
                attr:readonly=move || ctx.read_only.get()
                attr:required=move || ctx.required.get()
                attr:autocomplete="off"
                {..custom_attribute("autocorrect", "off")}
                attr:autocapitalize="off"
                attr:spellcheck="false"
                attr:aria-keyshortcuts="Alt+ArrowDown"
                attr:aria-label=move || ctx.label.get()
                attr:aria-labelledby=move || ctx.labelled_by.get()
                attr:aria-describedby=move || ctx.described_by.get()
                attr:aria-invalid=move || ctx.invalid.get().then_some("true")
                class="tabular-nums"
                on:input=move |ev| text.set(Some(event_target_value(&ev)))
                on:blur=move |_| read()
                on:keydown=on_key
            />
        }
        .add_any_attr(attrs)
        .add_any_attr(field.capture())
        .add_any_attr(ctx.focus_target.capture());
        view! {
            <InputGroup
                data_slot="time-picker-input"
                attr:data-disabled=move || flag(ctx.disabled.get())
                class=class
            >
                {input}
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    <PopoverTrigger disabled=ctx.disabled render=clock>
                        <Icon icon=lucide::CLOCK_ICON />
                    </PopoverTrigger>
                </InputGroupAddon>
            </InputGroup>
        }
        .into_any()
    })
}

// ------------------------------------------------------------------ panneau

fn default_panel() -> AnyView {
    view! {
        <TimePickerColumns />
        <TimePickerFooter />
    }
    .into_any()
}

/// Panneau flottant : les colonnes et le pied, ou ses enfants. Tab tourne à l'intérieur.
#[component]
pub fn TimePickerContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = Side::Bottom.into())] side: Signal<Side>,
    /// Écart avec le déclencheur, en pixels.
    #[prop(into, default = 4.0.into())]
    side_offset: Signal<f64>,
    #[prop(into, default = Align::Start.into())] align: Signal<Align>,
    #[prop(into, default = 0.0.into())] align_offset: Signal<f64>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let ctx = ctx();
    let class = Signal::derive(move || cn!("w-auto gap-0 overflow-hidden p-0", class.get().unwrap_or_default()));
    let children = StoredValue::new(children);
    view! {
        <PopoverContent
            side=side
            side_offset=side_offset
            align=align
            align_offset=align_offset
            class=class
            attr:aria-labelledby=move || ctx.labelled_by.get()
            attr:aria-label=move || ctx.panel_name()
            on:keydown=move |ev: KeyboardEvent| cycle_tab(&ev)
        >
            <Provider value=InPopup>
                {match children.get_value() {
                    Some(children) => children(),
                    None => default_panel(),
                }}
            </Provider>
        </PopoverContent>
    }
}

/// Les colonnes et le pied, affichés sur place.
///
/// Posé directement dans un [`TimePicker`](super::TimePicker), il donne un sélecteur toujours ouvert.
#[component]
pub fn TimePickerPanel(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = ctx();
    let inline = use_context::<InPopup>().is_none();
    view! {
        <div
            role=inline.then_some("group")
            aria-labelledby=move || ctx.labelled_by.get().filter(|_| inline)
            aria-label=move || ctx.panel_name().filter(|_| inline)
            data-slot="time-picker-panel"
            data-disabled=move || flag(ctx.disabled.get())
            class=move || cn!("flex w-fit flex-col", class.get().unwrap_or_default())
        >
            {match children {
                Some(children) => children(),
                None => default_panel(),
            }}
        </div>
    }
}

// ------------------------------------------------------------------ pied

/// La marge éloigne les boutons de l'arrondi du panneau, dans chaque style.
const FOOTER_CLASS: &str = "flex items-center justify-between gap-2 border-t style-vega:p-1.5 style-nova:p-1.5 style-maia:p-2 style-lyra:p-1.5 style-mira:p-1.5 style-luma:p-2.5 style-rhea:p-2.5 style-sera:p-1.5";

/// Rangée d'actions. Sans enfants : maintenant et effacer, plus OK dans un panneau flottant ou si une confirmation est
/// demandée.
#[component]
pub fn TimePickerFooter(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = ctx();
    let popup = use_context::<InPopup>().is_some();
    let confirms = Memo::new(move |_| popup || ctx.require_confirm.get());
    view! {
        <div data-slot="time-picker-footer" class=move || cn!(FOOTER_CLASS, class.get().unwrap_or_default())>
            {match children {
                Some(children) => children(),
                None => {
                    view! {
                        <TimePickerNow />
                        <TimePickerClear />
                        {move || confirms.get().then(|| view! { <TimePickerConfirm /> })}
                    }
                        .into_any()
                }
            }}
        </div>
    }
}

/// Choisit l'heure courante, ramenée au pas et dans les bornes.
#[component]
pub fn TimePickerNow(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = ButtonVariant::Ghost.into())] variant: Signal<ButtonVariant>,
    #[prop(into, default = ButtonSize::Sm.into())] size: Signal<ButtonSize>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = ctx();
    view! {
        <Button
            class=class
            variant=variant
            size=size
            disabled=Signal::derive(move || !ctx.editable())
            data_slot="time-picker-now"
            on:click=move |ev: MouseEvent| {
                if !ev.default_prevented() {
                    ctx.pick_now();
                }
            }
        >
            {children.map_or_else(|| ctx.labels().now.into_any(), |children| children())}
        </Button>
    }
}

/// Efface la valeur, puis donne le focus à la première colonne.
#[component]
pub fn TimePickerClear(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = ButtonVariant::Ghost.into())] variant: Signal<ButtonVariant>,
    #[prop(into, default = ButtonSize::Sm.into())] size: Signal<ButtonSize>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = ctx();
    view! {
        <Button
            class=Signal::derive(move || cn!("text-muted-foreground", class.get().unwrap_or_default()))
            variant=variant
            size=size
            disabled=Signal::derive(move || !ctx.editable())
            data_slot="time-picker-clear"
            on:click=move |ev: MouseEvent| {
                if ev.default_prevented() {
                    return;
                }
                ctx.select(None);
                if let Some(list) = ctx.first_list() {
                    focus(&list, true);
                }
            }
        >
            {children.map_or_else(|| ctx.labels().clear.into_any(), |children| children())}
        </Button>
    }
}

/// Retient le choix en attente et ferme le panneau.
#[component]
pub fn TimePickerConfirm(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Par défaut, bouton principal si une confirmation est demandée, sinon secondaire.
    #[prop(into, optional)]
    variant: MaybeProp<ButtonVariant>,
    #[prop(into, default = ButtonSize::Sm.into())] size: Signal<ButtonSize>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = ctx();
    let usual = move || if ctx.require_confirm.get() { ButtonVariant::Default } else { ButtonVariant::Secondary };
    view! {
        <Button
            class=class
            variant=Signal::derive(move || variant.get().unwrap_or_else(usual))
            size=size
            disabled=ctx.disabled
            data_slot="time-picker-confirm"
            on:click=move |ev: MouseEvent| {
                if !ev.default_prevented() {
                    ctx.confirm();
                }
            }
        >
            {children.map_or_else(|| ctx.labels().confirm.into_any(), |children| children())}
        </Button>
    }
}
