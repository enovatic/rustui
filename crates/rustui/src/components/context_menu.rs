//! Menu contextuel.

use super::menu_parts::{
    Mark, MenuItemVariant, checkbox_item, group, inset_by, label, plain_item, radio_group, radio_item, separator,
    sub_trigger_view,
};
use crate::As;
use crate::behavior::Controlled;
use crate::overlay::menu::{Menu, content, context_area};
use crate::overlay::parts::{Place, merged};
use crate::overlay::{Align, Side, portal};
use leptos::context::Provider;
use leptos::prelude::*;

/// Menu ouvert par un clic droit, ou un appui long au doigt.
#[component]
pub fn ContextMenu(
    /// État imposé. Sans cette prop, le menu gère son état lui-même.
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    #[prop(optional)] default_open: bool,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    /// Bloque la page tant que le menu est ouvert.
    #[prop(default = true)]
    modal: bool,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let disabled = Signal::derive(move || disabled.get().unwrap_or(false));
    let menu = Menu::context(Controlled::new(move || open.get(), default_open, on_open_change), modal, disabled);
    view! { <Provider value=menu>{children.map(|c| c())}</Provider> }
}

/// Portail supplémentaire, à placer autour du contenu d'un sous-menu.
#[component]
pub fn ContextMenuPortal(children: ChildrenFn) -> impl IntoView {
    let menu = expect_context::<Menu>();
    portal(menu.popup.wrapping(), Some("context-menu-portal"), move || children())
}

/// Zone sensible au clic droit.
#[component]
pub fn ContextMenuTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] render: Option<As>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let class = merged("cn-context-menu-trigger select-none", class);
    let render = render.unwrap_or_else(As::div).slot("context-menu-trigger").class(class);
    context_area(expect_context::<Menu>(), render).view(children)
}

const CONTENT: &str = "cn-context-menu-content cn-context-menu-content-logical cn-menu-target cn-menu-translucent z-50 max-h-(--available-height) origin-(--transform-origin) overflow-x-hidden overflow-y-auto outline-none";

#[component]
pub fn ContextMenuContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = Side::Right.into())] side: Signal<Side>,
    /// Écart avec le déclencheur, en pixels.
    #[prop(into, default = 0.0.into())]
    side_offset: Signal<f64>,
    #[prop(into, default = Align::Start.into())] align: Signal<Align>,
    #[prop(into, default = 4.0.into())] align_offset: Signal<f64>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let place = Place { side, align, side_offset, align_offset };
    content(expect_context::<Menu>(), "context-menu-content", merged(CONTENT, class), place, children)
}

/// Contenu d'un menu propre à un autre composant, nommé d'après lui.
pub(crate) fn context_menu_content(slot: &'static str, class: &'static str, children: ChildrenFn) -> AnyView {
    let place = Place {
        side: Side::Right.into(),
        align: Align::Start.into(),
        side_offset: 0.0.into(),
        align_offset: 4.0.into(),
    };
    content(expect_context::<Menu>(), slot, merged(CONTENT, class.into()), place, Some(children)).into_any()
}

#[component]
pub fn ContextMenuGroup(#[prop(optional)] children: Option<Children>) -> impl IntoView {
    group("context-menu-group", children)
}

#[component]
pub fn ContextMenuLabel(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Aligne le texte sur celui des éléments précédés d'une icône.
    #[prop(into, optional)]
    inset: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    label("context-menu-label", merged("cn-context-menu-label", class), inset, children)
}

#[component]
pub fn ContextMenuItem(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Aligne le texte sur celui des éléments précédés d'une icône.
    #[prop(into, optional)]
    inset: MaybeProp<bool>,
    #[prop(into, optional)] variant: MaybeProp<MenuItemVariant>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    /// Ferme le menu une fois l'élément choisi.
    #[prop(default = true)]
    close_on_click: bool,
    /// Élément à rendre, par exemple `As::a()` pour un lien.
    #[prop(into, optional)]
    render: Option<As>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let class = merged(
        "cn-context-menu-item group/context-menu-item relative flex cursor-default items-center outline-hidden select-none data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0",
        class,
    );
    let variant = Signal::derive(move || Some(variant.get().unwrap_or_default().as_str().to_string()));
    let render =
        render.unwrap_or_else(As::div).slot("context-menu-item").class(class).attrs([("data-variant", variant)]);
    plain_item(inset_by(render, inset), disabled, close_on_click, children)
}

/// Sous-menu : réunit son déclencheur et son contenu.
#[component]
pub fn ContextMenuSub(
    /// État imposé. Sans cette prop, le menu gère son état lui-même.
    #[prop(into, optional)]
    open: MaybeProp<bool>,
    #[prop(optional)] default_open: bool,
    #[prop(into, optional)] on_open_change: Option<Callback<bool>>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let disabled = Signal::derive(move || disabled.get().unwrap_or(false));
    let menu = Menu::sub(Controlled::new(move || open.get(), default_open, on_open_change), disabled);
    view! { <Provider value=menu>{children.map(|c| c())}</Provider> }
}

#[component]
pub fn ContextMenuSubTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Aligne le texte sur celui des éléments précédés d'une icône.
    #[prop(into, optional)]
    inset: MaybeProp<bool>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let class = merged(
        "cn-context-menu-sub-trigger flex cursor-default items-center outline-hidden select-none [&_svg]:pointer-events-none [&_svg]:shrink-0",
        class,
    );
    let render = inset_by(As::div().slot("context-menu-sub-trigger").class(class), inset);
    sub_trigger_view(render, disabled, children)
}

#[component]
pub fn ContextMenuSubContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = Side::Right.into())] side: Signal<Side>,
    /// Écart avec le déclencheur, en pixels.
    #[prop(into, default = 0.0.into())]
    side_offset: Signal<f64>,
    #[prop(into, default = Align::Start.into())] align: Signal<Align>,
    #[prop(into, default = 4.0.into())] align_offset: Signal<f64>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    // Comme dans l'original, `class` remplace ces classes au lieu de s'y ajouter.
    const DEFAULT: &str = "cn-context-menu-subcontent cn-menu-target cn-menu-translucent";
    let or_default = MaybeProp::derive(move || Some(class.get().unwrap_or_else(|| DEFAULT.to_string())));
    let place = Place { side, align, side_offset, align_offset };
    content(expect_context::<Menu>(), "context-menu-sub-content", merged(CONTENT, or_default), place, children)
}

#[component]
pub fn ContextMenuCheckboxItem(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Aligne le texte sur celui des éléments précédés d'une icône.
    #[prop(into, optional)]
    inset: MaybeProp<bool>,
    /// État imposé. Sans cette prop, l'élément gère son état lui-même.
    #[prop(into, optional)]
    checked: MaybeProp<bool>,
    #[prop(optional)] default_checked: bool,
    #[prop(into, optional)] on_checked_change: Option<Callback<bool>>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] close_on_click: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let class = merged(
        "cn-context-menu-checkbox-item relative flex cursor-default items-center outline-hidden select-none data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0",
        class,
    );
    let render = inset_by(As::div().slot("context-menu-checkbox-item").class(class), inset);
    let state = Controlled::new(move || checked.get(), default_checked, on_checked_change);
    checkbox_item(
        render,
        state,
        disabled,
        close_on_click,
        Mark { class: "cn-context-menu-item-indicator pointer-events-none", slot: None },
        children,
    )
}

#[component]
pub fn ContextMenuRadioGroup(
    /// Valeur imposée. Sans cette prop, le groupe gère son état lui-même.
    #[prop(into, optional)]
    value: MaybeProp<String>,
    #[prop(into, optional)] default_value: Option<String>,
    #[prop(into, optional)] on_value_change: Option<Callback<String>>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let value = Controlled::optional(value, default_value, on_value_change);
    radio_group("context-menu-radio-group", value, disabled, children)
}

#[component]
pub fn ContextMenuRadioItem(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Aligne le texte sur celui des éléments précédés d'une icône.
    #[prop(into, optional)]
    inset: MaybeProp<bool>,
    #[prop(into)] value: String,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] close_on_click: bool,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let class = merged(
        "cn-context-menu-radio-item relative flex cursor-default items-center outline-hidden select-none data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0",
        class,
    );
    let render = inset_by(As::div().slot("context-menu-radio-item").class(class), inset);
    radio_item(
        render,
        value,
        disabled,
        close_on_click,
        Mark { class: "cn-context-menu-item-indicator pointer-events-none", slot: None },
        children,
    )
}

#[component]
pub fn ContextMenuSeparator(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    separator("context-menu-separator", merged("cn-context-menu-separator", class))
}

#[component]
pub fn ContextMenuShortcut(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let class = merged("cn-context-menu-shortcut", class);
    view! { <span data-slot="context-menu-shortcut" class=move || class.get()>{children.map(|c| c())}</span> }
}
