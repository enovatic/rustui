//! Pastille, déclencheurs et panneau.

use super::color::to_css;
use super::controls::CHECKER;
use super::{
    ColorPickerArea, ColorPickerChannel, ColorPickerColor, ColorPickerCopy, ColorPickerEyeDropper, ColorPickerFields,
    ColorPickerSlider, ColorPickerSwatches, Ctx, ctx, parse_color, parse_with_browser, present, revert_on_escape,
    truth,
};
use crate::behavior::ElementSlot;
use crate::components::button::{InputGroupAddon, input_group_button_as};
use crate::components::field::InputGroupInput;
use crate::components::generated::{
    ButtonSize, ButtonVariant, InputGroup, InputGroupAddonAlign, InputGroupButtonSize, button_variants,
};
use crate::components::picker::{InPopup, cycle_tab};
use crate::components::popover::{PopoverContent, PopoverTrigger};
use crate::forward::forward_attrs;
use crate::icons::{Icon, lucide};
use crate::overlay::{Align, Side};
use crate::{As, cn};
use leptos::attr::custom::custom_attribute;
use leptos::context::Provider;
use leptos::ev;
use leptos::prelude::*;
use leptos::web_sys::KeyboardEvent;

// ------------------------------------------------------------------ pastille

/// Le trait intérieur garde visible une pastille blanche sur fond blanc.
const SWATCH_CLASS: &str = "forced-color-adjust-none relative inline-flex size-4 shrink-0 after:pointer-events-none after:absolute after:inset-0 after:rounded-[inherit] after:inset-ring after:inset-ring-foreground/10";
/// Le rayon de la case à cocher de shadcn dans chaque style.
const SWATCH_SQUARE: &str = "style-vega:rounded-[4px] style-nova:rounded-[4px] style-maia:rounded-[6px] style-lyra:rounded-none style-mira:rounded-[4px] style-luma:rounded-[5px] style-rhea:rounded-[5px] style-sera:rounded-none";
/// Une barre oblique, signe habituel de l'absence de couleur.
const EMPTY_SWATCH: &str = "linear-gradient(to top right, transparent calc(50% - 0.75px), var(--color-destructive) calc(50% - 0.75px) calc(50% + 0.75px), transparent calc(50% + 0.75px))";

pub(super) fn swatch_background(color: Option<ColorPickerColor>) -> String {
    let Some(color) = color else { return EMPTY_SWATCH.to_string() };
    let css = to_css(&color);
    if color.alpha < 1.0 { format!("linear-gradient({css}, {css}), {CHECKER}") } else { css }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ColorPickerSwatchShape {
    /// Suit le rayon de chaque style.
    #[default]
    Square,
    /// Ronde dans tous les styles.
    Circle,
}

/// Pastille de couleur : la valeur dans un bouton, ou n'importe quelle couleur dans un tableau ou une légende.
#[component]
pub fn ColorPickerSwatch(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Couleur à montrer ; un texte vide montre l'absence de couleur. Par défaut, la valeur du sélecteur, ce qui permet de
    /// s'en servir hors de lui.
    #[prop(into, optional)]
    color: MaybeProp<String>,
    #[prop(into, default = ColorPickerSwatchShape::Square.into())] shape: Signal<ColorPickerSwatchShape>,
    /// Nom lu par les outils d'assistance. Sans lui, la pastille leur est cachée.
    #[prop(into, optional)]
    label: MaybeProp<String>,
) -> impl IntoView {
    let picker = use_context::<Ctx>();
    let shown = Memo::new(move |_| match color.get() {
        Some(color) => parse_color(&color),
        None => picker.and_then(|ctx| ctx.color.get()),
    });
    let named = move || label.read().is_some();
    view! {
        <span
            role=move || named().then_some("img")
            aria-hidden=move || truth(!named())
            aria-label=move || label.get()
            data-slot="color-picker-swatch"
            data-empty=move || present(shown.get().is_none())
            class=move || {
                let radius = match shape.get() {
                    ColorPickerSwatchShape::Square => SWATCH_SQUARE,
                    ColorPickerSwatchShape::Circle => "rounded-full",
                };
                cn!(SWATCH_CLASS, radius, class.get().unwrap_or_default())
            }
            style=move || format!("background:{}", swatch_background(shown.get()))
        />
    }
}

// ------------------------------------------------------------------ déclencheurs

/// La valeur en texte, ou le texte de remplacement. Pour composer son propre bouton.
#[component]
pub fn ColorPickerValue(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] placeholder: MaybeProp<String>,
) -> impl IntoView {
    let ctx = ctx();
    view! {
        <span
            data-slot="color-picker-value"
            data-placeholder=move || present(ctx.color.get().is_none())
            class=move || cn!("truncate", class.get().unwrap_or_default())
        >
            {move || ctx.text().or_else(|| placeholder.get()).unwrap_or_else(|| ctx.labels().placeholder.to_string())}
        </span>
    }
}

/// `normal-case` et `tracking-normal` annulent les capitales du style sera : le bouton se lit comme un champ.
const TRIGGER_CLASS: &str =
    "font-normal normal-case tracking-normal tabular-nums data-placeholder:text-muted-foreground";

/// Bouton qui ouvre le sélecteur. Les enfants remplacent la pastille, la valeur et le chevron.
#[component]
pub fn ColorPickerTrigger(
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
        .slot("color-picker-trigger")
        .base(Signal::derive(move || button_variants(Some(variant.get()), size.get()).to_string()))
        .class(Signal::stored(TRIGGER_CLASS.to_string()))
        .class(Signal::stored(if children.is_none() { "justify-start" } else { "" }.to_string()))
        .attrs([
            ("id", ctx.id),
            ("aria-label", Signal::derive(move || label.get().or_else(|| ctx.label.get()))),
            ("aria-describedby", Signal::derive(move || ctx.described_by.get())),
            // Le libellé, puis le texte du bouton : un libellé seul remplacerait la valeur.
            (
                "aria-labelledby",
                Signal::derive(move || {
                    let by = labelled_by.get().or_else(|| ctx.labelled_by.get())?;
                    Some(format!("{by} {}", ctx.id.get().unwrap_or_default()))
                }),
            ),
            ("aria-invalid", invalid("true")),
            ("data-invalid", invalid("")),
            ("data-placeholder", Signal::derive(move || ctx.color.get().is_none().then(String::new))),
        ])
        .on(ev::keydown, move |ev: KeyboardEvent| {
            if !ev.default_prevented() {
                ctx.copy_on_shortcut(&ev);
            }
        })
        .with(ctx.focus_target.capture());
    view! {
        <PopoverTrigger class=class disabled=ctx.disabled render=render>
            {match children {
                Some(children) => children(),
                None => {
                    view! {
                        <ColorPickerSwatch attr:data-icon="inline-start" />
                        <ColorPickerValue placeholder=placeholder class="flex-1 text-start" />
                        <span data-icon="inline-end" aria-hidden="true" class="text-muted-foreground flex">
                            <Icon icon=lucide::CHEVRON_DOWN_ICON />
                        </span>
                    }
                        .into_any()
                }
            }}
        </PopoverTrigger>
    }
}

/// Champ où écrire la couleur, avec une pastille qui ouvre le sélecteur.
///
/// Il lit à la sortie du champ et sur Entrée toute couleur que le navigateur connaît, noms compris ; Échap rend la valeur
/// et Alt+Flèche bas ouvre le panneau. Les attributs `attr:` et `on:` vont au champ.
#[component]
pub fn ColorPickerInput(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] placeholder: MaybeProp<String>,
    /// Identifiant de la description. Par défaut, celui du sélecteur.
    #[prop(into, optional)]
    described_by: MaybeProp<String>,
) -> impl IntoView {
    let ctx = ctx();
    let field = ElementSlot::new();
    // `None` tant que le champ montre la valeur, et non une saisie en cours.
    let text = RwSignal::new(None::<String>);
    let current = Memo::new(move |_| ctx.text().unwrap_or_default());
    let shown = move || text.get().unwrap_or_else(|| current.get());
    revert_on_escape(field, Signal::derive(move || text.read().is_some()), move || text.set(None));
    let read = move || {
        // Le navigateur annonce aussi la perte du focus d'un champ qu'on vient de supprimer avec son panneau.
        let Some(typed) = text.try_get_untracked().flatten() else { return };
        text.set(None);
        if typed == current.get_untracked() {
            return;
        }
        if typed.trim().is_empty() {
            ctx.change(None);
        } else if let Some(color) = parse_color(&typed).or_else(|| parse_with_browser(typed.trim())) {
            ctx.change(Some(color));
        }
    };
    let on_key = move |ev: KeyboardEvent| {
        if ev.default_prevented() || ctx.copy_on_shortcut(&ev) {
            return;
        }
        match ev.key().as_str() {
            "Enter" => read(),
            "ArrowDown" if ev.alt_key() => {
                ev.prevent_default();
                read();
                ctx.set_open(true);
            }
            _ => {}
        }
    };
    let swatch = input_group_button_as(ButtonVariant::Ghost, InputGroupButtonSize::IconXs)
        .slot("color-picker-input-trigger")
        .attr("aria-label", ctx.labels().open_picker);
    forward_attrs(field, move |attrs| {
        let input = view! {
            <InputGroupInput
                attr:id=move || ctx.id.get()
                attr:value=shown
                prop:value=shown
                attr:placeholder=move || placeholder.get().unwrap_or_else(|| ctx.labels().placeholder.to_string())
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
                attr:aria-describedby=move || described_by.get().or_else(|| ctx.described_by.get())
                attr:aria-invalid=move || truth(ctx.invalid.get())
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
                data_slot="color-picker-input"
                attr:data-disabled=move || present(ctx.disabled.get())
                class=class
            >
                <InputGroupAddon align=InputGroupAddonAlign::InlineStart>
                    <PopoverTrigger disabled=ctx.disabled render=swatch>
                        <ColorPickerSwatch />
                    </PopoverTrigger>
                </InputGroupAddon>
                {input}
            </InputGroup>
        }
        .into_any()
    })
}

// ------------------------------------------------------------------ panneau

/// Panneau flottant : celui par défaut, ou ses enfants. Tab tourne à l'intérieur.
#[component]
pub fn ColorPickerContent(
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
    let name = move || {
        ctx.labelled_by.read().is_none().then(|| ctx.label.get().unwrap_or_else(|| ctx.labels().panel.to_string()))
    };
    // OKLCH et l'opacité demandent quatre champs, donc plus de place, et davantage sur un petit écran où leur texte grandit.
    let width = move || {
        if ctx.alpha.get() {
            "[--color-picker-content-width:--spacing(96)] md:[--color-picker-content-width:--spacing(84)]"
        } else {
            "[--color-picker-content-width:--spacing(72)]"
        }
    };
    let class = Signal::derive(move || {
        cn!("w-(--color-picker-content-width) max-w-[calc(100vw-1rem)]", width(), class.get().unwrap_or_default())
    });
    let children = StoredValue::new(children);
    view! {
        <PopoverContent
            side=side
            side_offset=side_offset
            align=align
            align_offset=align_offset
            class=class
            attr:aria-labelledby=move || ctx.labelled_by.get()
            attr:aria-label=name
            on:keydown=move |ev: KeyboardEvent| cycle_tab(&ev)
        >
            <Provider value=InPopup>
                {match children.get_value() {
                    Some(children) => children(),
                    None => view! { <ColorPickerPanel /> }.into_any(),
                }}
            </Provider>
        </PopoverContent>
    }
}

/// Un peu plus serré que l'écart du panneau flottant de chaque style : le carré, les curseurs et les champs se lisent comme
/// un seul contrôle.
const PANEL_CLASS: &str = "flex w-full min-w-0 flex-col style-vega:gap-3 style-nova:gap-2.5 style-maia:gap-3 style-lyra:gap-2.5 style-mira:gap-2.5 style-luma:gap-3 style-rhea:gap-3 style-sera:gap-3";

/// Le carré, les curseurs, les champs et les pastilles, affichés sur place.
///
/// Posé directement dans un [`ColorPicker`](super::ColorPicker), il donne un sélecteur toujours ouvert.
#[component]
pub fn ColorPickerPanel(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = ctx();
    let inline = use_context::<InPopup>().is_none();
    let name = move || {
        let alone = inline && ctx.labelled_by.read().is_none();
        alone.then(|| ctx.label.get().unwrap_or_else(|| ctx.labels().panel.to_string()))
    };
    view! {
        <div
            role=inline.then_some("group")
            aria-labelledby=move || ctx.labelled_by.get().filter(|_| inline)
            aria-label=name
            data-slot="color-picker-panel"
            data-disabled=move || present(ctx.disabled.get())
            class=move || cn!(PANEL_CLASS, class.get().unwrap_or_default())
        >
            {match children {
                Some(children) => children(),
                None => default_panel(ctx),
            }}
        </div>
    }
}

fn default_panel(ctx: Ctx) -> AnyView {
    let alpha = Memo::new(move |_| ctx.alpha.get());
    let has_swatches = Memo::new(move |_| ctx.swatches.with(|all| !all.is_empty()));
    view! {
        <ColorPickerArea />
        <div class="flex items-center gap-3">
            <ColorPickerEyeDropper />
            <div class="flex min-w-0 flex-1 flex-col gap-2.5">
                <ColorPickerSlider channel=ColorPickerChannel::Hue />
                {move || alpha.get().then(|| view! { <ColorPickerSlider channel=ColorPickerChannel::Alpha /> })}
            </div>
            <ColorPickerCopy />
        </div>
        <ColorPickerFields />
        {move || has_swatches.get().then(|| view! { <ColorPickerSwatches colors=ctx.swatches /> })}
    }
    .into_any()
}
