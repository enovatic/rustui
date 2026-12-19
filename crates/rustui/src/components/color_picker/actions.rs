//! Pipette, copie et effacement.

use super::{ColorPickerFormat, ctx, parse_color, present};
use crate::components::button::Button;
use crate::components::generated::{ButtonSize, ButtonVariant};
use crate::icons::{Icon, lucide};
use crate::overlay::parts::live;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::MouseEvent;

/// `EyeDropper`, que seuls certains navigateurs fournissent.
fn eye_dropper() -> Option<js_sys::Function> {
    js_sys::Reflect::get(&window(), &"EyeDropper".into()).ok()?.dyn_into().ok()
}

/// Couleur prise à l'écran. Échap annule.
async fn sample() -> Result<Option<String>, JsValue> {
    let Some(constructor) = eye_dropper() else { return Ok(None) };
    let dropper = js_sys::Reflect::construct(&constructor, &js_sys::Array::new())?;
    let open: js_sys::Function = js_sys::Reflect::get(&dropper, &"open".into())?.dyn_into()?;
    let picked = wasm_bindgen_futures::JsFuture::from(js_sys::Promise::from(open.call0(&dropper)?)).await?;
    Ok(js_sys::Reflect::get(&picked, &"sRGBHex".into())?.as_string())
}

/// Prend une couleur n'importe où à l'écran, en gardant l'opacité en cours.
///
/// N'affiche rien si le navigateur n'a pas de pipette (Firefox, Safari).
#[component]
pub fn ColorPickerEyeDropper(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = ButtonVariant::Ghost.into())] variant: Signal<ButtonVariant>,
    #[prop(into, default = ButtonSize::IconSm.into())] size: Signal<ButtonSize>,
    /// Nom du bouton.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let ctx = ctx();
    let live = live();
    let supported = Memo::new(move |_| live.get() && eye_dropper().is_some());
    let on_click = move |ev: MouseEvent| {
        if ev.default_prevented() {
            return;
        }
        spawn_local(async move {
            if let Ok(Some(hex)) = sample().await
                && let Some(picked) = parse_color(&hex)
            {
                ctx.change(Some(picked.with_alpha(ctx.latest_color().alpha)));
            }
        });
    };
    move || {
        let children = children.clone();
        supported.get().then(|| {
            view! {
                <Button
                    class=class
                    variant=variant
                    size=size
                    disabled=Signal::derive(move || !ctx.editable())
                    data_slot="color-picker-eye-dropper"
                    attr:aria-label=move || {
                        label.get().unwrap_or_else(|| ctx.labels().eye_dropper.to_string())
                    }
                    on:click=on_click
                >
                    {match children {
                        Some(children) => children(),
                        None => view! { <Icon icon=lucide::PIPETTE_ICON /> }.into_any(),
                    }}
                </Button>
            }
        })
    }
}

/// Copie la valeur et le confirme un instant.
#[component]
pub fn ColorPickerCopy(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Format copié. Par défaut, celui qui est à l'écran : celui des champs, sinon celui du sélecteur.
    #[prop(into, optional)]
    format: MaybeProp<ColorPickerFormat>,
    #[prop(into, default = ButtonVariant::Ghost.into())] variant: Signal<ButtonVariant>,
    #[prop(into, default = ButtonSize::IconSm.into())] size: Signal<ButtonSize>,
    /// Nom du bouton.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = ctx();
    let target = move || format.get().unwrap_or_else(|| ctx.shown_format());
    let copied = Memo::new(move |_| ctx.copied.get() == Some(target()));
    let name = move || {
        label.get().unwrap_or_else(|| {
            let labels = ctx.labels();
            if copied.get() { labels.copied } else { labels.copy }.to_string()
        })
    };
    view! {
        <Button
            class=class
            variant=variant
            size=size
            disabled=Signal::derive(move || ctx.disabled.get() || ctx.color.get().is_none())
            data_slot="color-picker-copy"
            attr:aria-label=name
            attr:aria-keyshortcuts="Control+C Meta+C"
            attr:data-copied=move || present(copied.get())
            on:click=move |ev: MouseEvent| {
                if !ev.default_prevented() {
                    ctx.copy(Some(untrack(target)));
                }
            }
        >
            {match children {
                Some(children) => children(),
                None => {
                    let icon = Signal::derive(move || if copied.get() { lucide::CHECK_ICON } else { lucide::COPY_ICON });
                    view! { <Icon icon=icon /> }.into_any()
                }
            }}
        </Button>
    }
}

/// Efface la valeur, pour une couleur facultative.
///
/// Le bouton reste actif quand la valeur est vide : se désactiver au clic rendrait le focus à la page.
#[component]
pub fn ColorPickerClear(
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
            data_slot="color-picker-clear"
            on:click=move |ev: MouseEvent| {
                if !ev.default_prevented() {
                    ctx.change(None);
                }
            }
        >
            {match children {
                Some(children) => children(),
                None => ctx.labels().clear.into_any(),
            }}
        </Button>
    }
}
