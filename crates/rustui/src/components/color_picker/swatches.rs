//! Pastilles proposées.

use super::parts::{ColorPickerSwatchShape, swatch_background};
use super::{ColorPickerFormat, ctx, format_color, parse_color, pick_foreground_color, present, truth};
use crate::behavior::auto_id;
use crate::cn;
use crate::icons::{Icon, lucide};
use crate::overlay::dom::{css, current_of, query_all, style_of};
use leptos::context::Provider;
use leptos::prelude::*;
use leptos::web_sys::{FocusEvent, HtmlElement, KeyboardEvent, ScrollIntoViewOptions, ScrollLogicalPosition};

/// Couleur proposée, avec son nom éventuel.
///
/// ```
/// use rustui::ColorPickerPreset;
/// let colors: Vec<ColorPickerPreset> = vec!["#ef4444".into(), ("#22c55e", "Green").into()];
/// assert_eq!(colors[1].label.as_deref(), Some("Green"));
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColorPickerPreset {
    /// Toute couleur que [`parse_color`] sait lire.
    pub value: String,
    /// Nom lu à la place de celui déduit de la couleur.
    pub label: Option<String>,
}

impl From<&str> for ColorPickerPreset {
    fn from(value: &str) -> Self {
        Self { value: value.to_string(), label: None }
    }
}
impl From<String> for ColorPickerPreset {
    fn from(value: String) -> Self {
        Self { value, label: None }
    }
}
impl From<(&str, &str)> for ColorPickerPreset {
    fn from((value, label): (&str, &str)) -> Self {
        Self { value: value.to_string(), label: Some(label.to_string()) }
    }
}

#[derive(Clone, Copy)]
struct SwatchesContext {
    shape: Signal<ColorPickerSwatchShape>,
    /// Pastille désignée au clavier.
    active: RwSignal<Option<String>>,
}

const OPTION: &str = "[data-slot=\"color-picker-swatch-item\"]:not([aria-disabled=\"true\"])";

/// Pastilles en liste : un seul arrêt de Tab, les flèches les parcourent dans l'ordre, Entrée ou Espace choisit.
///
/// La variable `--color-picker-swatch-size` règle leur taille.
#[component]
pub fn ColorPickerSwatches(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] colors: Signal<Vec<ColorPickerPreset>>,
    #[prop(into, default = ColorPickerSwatchShape::Square.into())] shape: Signal<ColorPickerSwatchShape>,
    /// Nom de la liste.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    /// Remplace les pastilles de `colors`, par des [`ColorPickerSwatchItem`].
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let ctx = ctx();
    let active = RwSignal::new(None::<String>);
    let activate = move |option: &HtmlElement| {
        active.set(Some(option.id()));
        let nearest = ScrollIntoViewOptions::new();
        nearest.set_block(ScrollLogicalPosition::Nearest);
        option.scroll_into_view_with_scroll_into_view_options(&nearest);
    };
    let on_focus = move |ev: FocusEvent| {
        let Some(list) = current_of(&ev).filter(|_| ev.target() == ev.current_target()) else { return };
        let found = active.get_untracked().and_then(|id| document().get_element_by_id(&id));
        if found.is_none() {
            let selected = query_all(&list, &format!("{OPTION}[aria-selected=\"true\"]"));
            active.set(selected.first().map(|option| option.id()));
        }
    };
    let on_key = move |ev: KeyboardEvent| {
        if ev.default_prevented() || ctx.copy_on_shortcut(&ev) || ctx.disabled.get_untracked() {
            return;
        }
        let Some(list) = current_of(&ev) else { return };
        let options = query_all(&list, OPTION);
        let current = active.get_untracked().and_then(|id| options.iter().position(|option| option.id() == id));
        let last = options.len().saturating_sub(1);
        let key = ev.key();
        let forward = match key.as_str() {
            "Enter" | " " => {
                ev.prevent_default();
                if let Some(at) = current {
                    options[at].click();
                }
                return;
            }
            "ArrowLeft" | "ArrowRight" => {
                let rtl = css(&style_of(&list), "direction") == "rtl";
                (key == "ArrowRight") != rtl
            }
            "ArrowUp" | "ArrowDown" | "Home" | "End" => key == "ArrowDown",
            _ => return,
        };
        ev.prevent_default();
        let next = match (key.as_str(), current) {
            ("Home", _) | (_, None) if key != "End" => 0,
            ("End", _) => last,
            (_, Some(at)) if forward => (at + 1).min(last),
            (_, at) => at.unwrap_or_default().saturating_sub(1),
        };
        if let Some(option) = options.get(next) {
            activate(option);
        }
    };
    let has_children = children.is_some();
    let listed = move || if has_children { Vec::new() } else { colors.get().into_iter().enumerate().collect() };
    view! {
        <Provider value=SwatchesContext { shape, active }>
            <div
                role="listbox"
                tabindex=move || if ctx.disabled.get() { "-1" } else { "0" }
                aria-label=move || label.get().unwrap_or_else(|| ctx.labels().swatches.to_string())
                aria-activedescendant=move || active.get()
                aria-disabled=move || truth(ctx.disabled.get())
                aria-readonly=move || truth(ctx.read_only.get())
                data-slot="color-picker-swatches"
                data-empty=move || present(active.read().is_none())
                class=move || {
                    cn!(
                        "group/color-picker-swatches data-empty:focus-visible:outline-ring grid grid-cols-[repeat(auto-fill,var(--color-picker-swatch-size))] justify-between gap-x-1 gap-y-1.5 outline-none [--color-picker-swatch-size:calc(var(--spacing)*6)] aria-disabled:opacity-50 data-empty:focus-visible:outline-2 data-empty:focus-visible:outline-offset-2",
                        class.get().unwrap_or_default()
                    )
                }
                on:focus=on_focus
                on:keydown=on_key
            >
                {children.map(|children| children())}
                <For each=listed key=|(index, color)| (*index, color.value.clone()) let((_, color))>
                    <ColorPickerSwatchItem value=color.value label=color.label />
                </For>
            </div>
        </Provider>
    }
}

/// Le rayon d'un élément de la liste déroulante de shadcn dans chaque style.
const SWATCH_ITEM_SQUARE: &str = "style-vega:rounded-sm style-nova:rounded-md style-maia:rounded-lg style-lyra:rounded-none style-mira:rounded-md style-luma:rounded-lg style-rhea:rounded-lg style-sera:rounded-none";
const SWATCH_ITEM_CLASS: &str = "forced-color-adjust-none relative flex size-(--color-picker-swatch-size) shrink-0 cursor-default items-center justify-center outline-offset-2 transition-[scale] duration-150 after:pointer-events-none after:absolute after:inset-0 after:rounded-[inherit] after:inset-ring after:inset-ring-foreground/10 not-aria-disabled:hover:scale-110 aria-disabled:opacity-40 motion-reduce:transition-none group-focus-visible/color-picker-swatches:data-active:outline-2 group-focus-visible/color-picker-swatches:data-active:outline-ring [&_svg]:size-3.5";

/// Une couleur proposée. Elle est cochée tant qu'elle est la valeur du sélecteur.
#[component]
pub fn ColorPickerSwatchItem(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Toute couleur que [`parse_color`] sait lire.
    #[prop(into)]
    value: String,
    /// Nom lu à la place de celui déduit de la couleur.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    #[prop(into, default = false.into())] disabled: Signal<bool>,
) -> impl IntoView {
    let ctx = ctx();
    let around = use_context::<SwatchesContext>();
    let id = auto_id(MaybeProp::default());
    let parsed = parse_color(&value);
    let color = Memo::new(move |_| parsed.map(|color| if ctx.alpha.get() { color } else { color.with_alpha(1.0) }));
    let hex = |color| format_color(&color, ColorPickerFormat::Hex);
    let selected = Memo::new(move |_| color.get().is_some_and(|own| ctx.color.get().map(hex) == Some(hex(own))));
    let inactive = move || disabled.get() || color.get().is_none();
    let name = move || {
        label
            .get()
            .unwrap_or_else(|| color.get().map_or_else(|| value.clone(), |color| (ctx.labels().color_name)(&color)))
    };
    view! {
        <div
            id=move || id.get()
            role="option"
            aria-selected=move || selected.get().to_string()
            aria-disabled=move || truth(inactive())
            aria-label=name
            data-slot="color-picker-swatch-item"
            data-active=move || {
                present(around.is_some_and(|around| around.active.read().is_some() && around.active.get() == id.get()))
            }
            data-selected=move || present(selected.get())
            class=move || {
                let round = around.is_some_and(|around| around.shape.get() == ColorPickerSwatchShape::Circle);
                cn!(
                    SWATCH_ITEM_CLASS, if round { "rounded-full" } else { SWATCH_ITEM_SQUARE }, class.get()
                    .unwrap_or_default()
                )
            }
            style=move || {
                // La coche se lit comme un texte sur la pastille.
                let check = color.get().map_or("#000", |color| pick_foreground_color(&color, "#fff", "#000"));
                format!("background:{};color:{check}", swatch_background(color.get()))
            }
            on:click=move |ev| {
                if ev.default_prevented() || untrack(inactive) || !ctx.can_edit() {
                    return;
                }
                if let Some(around) = around {
                    around.active.set(id.get_untracked());
                }
                ctx.change(color.get_untracked());
            }
        >
            {move || selected.get().then(|| view! { <Icon icon=lucide::CHECK_ICON /> })}
        </div>
    }
}
