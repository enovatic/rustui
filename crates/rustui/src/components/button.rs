use super::generated::{
    ButtonSize, ButtonVariant, InputGroupAddonAlign, InputGroupButtonSize, button_variants, input_group_addon_variants,
    input_group_button_variants,
};
use super::misc::{Orientation, Separator};
use crate::behavior::{InGroup, space_clicks, swallow_space};
use crate::overlay::popup::ClickOwner;
use crate::{As, cn};
use leptos::context::Provider;
use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement, KeyboardEvent, MouseEvent};

#[component]
pub fn Button(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] variant: MaybeProp<ButtonVariant>,
    #[prop(into, optional)] size: MaybeProp<ButtonSize>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    /// Attribut `type` du bouton natif.
    #[prop(default = "button")]
    r#type: &'static str,
    /// Remplace le `<button>`, par exemple `As::a().attr("href", "/")`.
    #[prop(into, optional)]
    render: Option<As>,
    /// Faux : l'élément de `render` est annoncé comme un bouton. Vrai : il garde son propre rôle, celui d'un lien par exemple.
    /// Par défaut, vrai seulement pour un `<button>`.
    #[prop(optional)]
    native_button: Option<bool>,
    #[prop(default = "button")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let render = render.unwrap_or_else(As::button);
    let native = native_button.unwrap_or(render.is_native_button());
    // Dans un groupe parcouru avec les flèches, l'ordre de Tab est celui du navigateur et Espace agit dès l'appui.
    let grouped = use_context::<InGroup>().is_some();
    let quick = grouped && render.is_native_button();
    let off = move || disabled.get().unwrap_or(false);
    let when_off = move |value: &'static str| Signal::derive(move || off().then(|| value.to_string()));
    let never = || Signal::stored(None::<String>);
    render
        .slot(data_slot)
        .class(Signal::derive(move || cn!(button_variants(variant.get(), size.get()), class.get().unwrap_or_default())))
        .attrs([
            ("type", Signal::stored(native.then(|| r#type.to_string()))),
            ("role", Signal::stored((!native).then(|| "button".to_string()))),
            (
                "tabindex",
                Signal::derive(move || (!grouped).then(|| if off() && !native { "-1" } else { "0" }.to_string())),
            ),
            ("data-disabled", when_off("")),
            ("disabled", if native { when_off("") } else { never() }),
            ("aria-disabled", if native { never() } else { when_off("true") }),
        ])
        .on(ev::keydown, move |ev: KeyboardEvent| {
            if quick {
                space_clicks(&ev);
            }
        })
        .on(ev::keyup, move |ev: KeyboardEvent| {
            if quick {
                swallow_space(&ev);
            }
        })
        .keyboard_click()
        .view(children)
}

/// Apparence d'un bouton, à passer à la prop `render` d'un autre composant.
pub fn button_as(variant: ButtonVariant, size: ButtonSize) -> As {
    As::button()
        .base(Signal::stored(button_variants(Some(variant), Some(size)).to_string()))
        .attr("type", "button")
        .attr("tabindex", "0")
}

/// Apparence d'un bouton de groupe de saisie, à passer à la prop `render` d'un autre composant.
pub fn input_group_button_as(variant: ButtonVariant, size: InputGroupButtonSize) -> As {
    let class = cn!(button_variants(Some(variant), None), input_group_button_variants(Some(size)));
    As::button()
        .base(Signal::stored(class.to_string()))
        .attr("type", "button")
        .attr("tabindex", "0")
        .attr("data-size", size.as_str())
}

/// Apparence d'un ornement de groupe de saisie, à passer à la prop `render` d'un autre composant.
pub fn input_group_addon_as(align: InputGroupAddonAlign) -> As {
    As::div()
        .base(Signal::stored(input_group_addon_variants(Some(align)).to_string()))
        .attr("role", "group")
        .attr("data-align", align.as_str())
}

#[component]
pub fn ButtonGroupSeparator(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = Orientation::Vertical.into())] orientation: Signal<Orientation>,
) -> impl IntoView {
    view! {
        <Separator
            data_slot="button-group-separator"
            orientation=orientation
            class=Signal::derive(move || {
                cn!(
                    "cn-button-group-separator relative self-stretch data-horizontal:mx-px data-horizontal:w-auto data-vertical:my-px data-vertical:h-auto",
                    class.get().unwrap_or_default()
                )
            })
        />
    }
}

/// Un clic sur l'ornement, ou sur un menu ouvert depuis lui, donne le focus au champ, sauf s'il vise un bouton.
fn focus_sibling_input(addon: NodeRef<Div>, ev: MouseEvent) {
    let target = ev.target().and_then(|t| t.dyn_into::<Element>().ok());
    if target.is_some_and(|t| t.closest("button").ok().flatten().is_some()) {
        return;
    }
    let input = addon
        .get_untracked()
        .and_then(|addon| addon.parent_element())
        .and_then(|group| group.query_selector("input").ok().flatten())
        .and_then(|el| el.dyn_into::<HtmlElement>().ok());
    if let Some(input) = input {
        let _ = input.focus();
    }
}

#[component]
pub fn InputGroupAddon(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] align: MaybeProp<InputGroupAddonAlign>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let addon = NodeRef::<Div>::new();
    let react = Callback::new(move |ev| focus_sibling_input(addon, ev));
    view! {
        <div
            node_ref=addon
            role="group"
            data-slot="input-group-addon"
            data-align=move || align.get().unwrap_or_default().as_str()
            class=move || cn!(input_group_addon_variants(align.get()), class.get().unwrap_or_default())
            on:click=move |ev| react.run(ev)
        >
            <Provider value=ClickOwner(Some(react))>{children.map(|c| c())}</Provider>
        </div>
    }
}

#[component]
pub fn InputGroupButton(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = ButtonVariant::Ghost.into())] variant: Signal<ButtonVariant>,
    #[prop(into, optional)] size: MaybeProp<InputGroupButtonSize>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(default = "button")] r#type: &'static str,
    #[prop(default = "button")] data_slot: &'static str,
    #[prop(into, optional)] render: Option<As>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let render = render
        .unwrap_or_else(As::button)
        .attrs([("data-size", Signal::derive(move || Some(size.get().unwrap_or_default().as_str().to_string())))]);
    view! {
        <Button
            r#type=r#type
            variant=variant
            disabled=disabled
            data_slot=data_slot
            render=render
            class=Signal::derive(move || {
                cn!(input_group_button_variants(size.get()), class.get().unwrap_or_default())
            })
        >
            {children.map(|c| c())}
        </Button>
    }
}
