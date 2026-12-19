//! Menu déroulant et ses sous-menus.

use super::menu_parts::{
    Mark, MenuItemVariant, checkbox_item, group, inset_by, label, plain_item, radio_group, radio_item, separator,
    sub_trigger_view,
};
use crate::As;
use crate::behavior::Controlled;
use crate::overlay::menu::{HOVER_DELAY, Menu, TriggerOptions, content, content_to, trigger};
use crate::overlay::parts::{Place, merged, own_class};
use crate::overlay::{Align, Side, portal};
use leptos::context::Provider;
use leptos::prelude::*;
use leptos::web_sys::HtmlElement;

/// Menu déroulant, ouvert par un bouton.
#[component]
pub fn DropdownMenu(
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
    let menu = Menu::root(Controlled::new(move || open.get(), default_open, on_open_change), modal, disabled);
    view! { <Provider value=menu>{children.map(|c| c())}</Provider> }
}

/// Portail supplémentaire, à placer autour du contenu d'un sous-menu.
#[component]
pub fn DropdownMenuPortal(children: ChildrenFn) -> impl IntoView {
    let menu = expect_context::<Menu>();
    portal(menu.popup.wrapping(), Some("dropdown-menu-portal"), move || children())
}

#[component]
pub fn DropdownMenuTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Élément à rendre, par exemple [`button_as`](crate::button_as) pour l'apparence d'un bouton.
    #[prop(into, optional)]
    render: Option<As>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    /// Ouvre aussi au survol.
    #[prop(optional)]
    open_on_hover: bool,
    /// Attente avant l'ouverture au survol, en millisecondes.
    #[prop(default = HOVER_DELAY)]
    delay: f64,
    /// Attente avant la fermeture au survol, en millisecondes.
    #[prop(optional)]
    close_delay: f64,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let render = render.unwrap_or_else(As::button).slot("dropdown-menu-trigger").class(own_class(class));
    let disabled = Signal::derive(move || disabled.get().unwrap_or(false));
    let options = TriggerOptions { disabled, open_on_hover, delay, close_delay };
    trigger(expect_context::<Menu>(), render, options, children)
}

#[component]
pub fn DropdownMenuContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = Side::Bottom.into())] side: Signal<Side>,
    /// Écart avec le déclencheur, en pixels.
    #[prop(into, default = 4.0.into())]
    side_offset: Signal<f64>,
    #[prop(into, default = Align::Start.into())] align: Signal<Align>,
    #[prop(into, default = 0.0.into())] align_offset: Signal<f64>,
    /// Choisit l'élément qui prend le focus à la fermeture. Par défaut, le déclencheur.
    #[prop(into, optional)]
    final_focus: Option<Callback<(), Option<HtmlElement>>>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let place = Place { side, align, side_offset, align_offset };
    content_to(
        expect_context::<Menu>(),
        "dropdown-menu-content",
        merged(
            "cn-dropdown-menu-content cn-dropdown-menu-content-logical cn-menu-target cn-menu-translucent z-50 max-h-(--available-height) w-(--anchor-width) origin-(--transform-origin) overflow-x-hidden overflow-y-auto outline-none data-closed:overflow-hidden",
            class,
        ),
        place,
        final_focus,
        children,
    )
}

#[component]
pub fn DropdownMenuGroup(#[prop(optional)] children: Option<Children>) -> impl IntoView {
    group("dropdown-menu-group", children)
}

#[component]
pub fn DropdownMenuLabel(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Aligne le texte sur celui des éléments précédés d'une icône.
    #[prop(into, optional)]
    inset: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    label("dropdown-menu-label", merged("cn-dropdown-menu-label", class), inset, children)
}

#[component]
pub fn DropdownMenuItem(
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
        "cn-dropdown-menu-item group/dropdown-menu-item relative flex cursor-default items-center outline-hidden select-none data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0",
        class,
    );
    let variant = Signal::derive(move || Some(variant.get().unwrap_or_default().as_str().to_string()));
    let render =
        render.unwrap_or_else(As::div).slot("dropdown-menu-item").class(class).attrs([("data-variant", variant)]);
    plain_item(inset_by(render, inset), disabled, close_on_click, children)
}

/// Sous-menu : réunit son déclencheur et son contenu.
#[component]
pub fn DropdownMenuSub(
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
pub fn DropdownMenuSubTrigger(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Aligne le texte sur celui des éléments précédés d'une icône.
    #[prop(into, optional)]
    inset: MaybeProp<bool>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let class = merged(
        "cn-dropdown-menu-sub-trigger flex cursor-default items-center outline-hidden select-none data-popup-open:bg-accent data-popup-open:text-accent-foreground [&_svg]:pointer-events-none [&_svg]:shrink-0",
        class,
    );
    let render = inset_by(As::div().slot("dropdown-menu-sub-trigger").class(class), inset);
    sub_trigger_view(render, disabled, children)
}

#[component]
pub fn DropdownMenuSubContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, default = Side::Right.into())] side: Signal<Side>,
    /// Écart avec le déclencheur, en pixels.
    #[prop(into, default = 0.0.into())]
    side_offset: Signal<f64>,
    #[prop(into, default = Align::Start.into())] align: Signal<Align>,
    #[prop(into, default = (-3.0).into())] align_offset: Signal<f64>,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let place = Place { side, align, side_offset, align_offset };
    content(
        expect_context::<Menu>(),
        "dropdown-menu-sub-content",
        merged(
            "cn-dropdown-menu-content cn-dropdown-menu-content-logical cn-menu-target cn-menu-translucent z-50 max-h-(--available-height) w-(--anchor-width) origin-(--transform-origin) overflow-x-hidden overflow-y-auto outline-none data-closed:overflow-hidden cn-dropdown-menu-sub-content cn-menu-target cn-menu-translucent w-auto",
            class,
        ),
        place,
        children,
    )
}

#[component]
pub fn DropdownMenuCheckboxItem(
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
        "cn-dropdown-menu-checkbox-item relative flex cursor-default items-center outline-hidden select-none data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0",
        class,
    );
    let render = inset_by(As::div().slot("dropdown-menu-checkbox-item").class(class), inset);
    let state = Controlled::new(move || checked.get(), default_checked, on_checked_change);
    checkbox_item(
        render,
        state,
        disabled,
        close_on_click,
        Mark {
            class: "cn-dropdown-menu-item-indicator pointer-events-none",
            slot: Some("dropdown-menu-checkbox-item-indicator"),
        },
        children,
    )
}

#[component]
pub fn DropdownMenuRadioGroup(
    /// Valeur imposée. Sans cette prop, le groupe gère son état lui-même.
    #[prop(into, optional)]
    value: MaybeProp<String>,
    #[prop(into, optional)] default_value: Option<String>,
    #[prop(into, optional)] on_value_change: Option<Callback<String>>,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let value = Controlled::optional(value, default_value, on_value_change);
    radio_group("dropdown-menu-radio-group", value, disabled, children)
}

#[component]
pub fn DropdownMenuRadioItem(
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
        "cn-dropdown-menu-radio-item relative flex cursor-default items-center outline-hidden select-none data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0",
        class,
    );
    let render = inset_by(As::div().slot("dropdown-menu-radio-item").class(class), inset);
    radio_item(
        render,
        value,
        disabled,
        close_on_click,
        Mark {
            class: "cn-dropdown-menu-item-indicator pointer-events-none",
            slot: Some("dropdown-menu-radio-item-indicator"),
        },
        children,
    )
}

#[component]
pub fn DropdownMenuSeparator(#[prop(into, optional)] class: MaybeProp<String>) -> impl IntoView {
    separator("dropdown-menu-separator", merged("cn-dropdown-menu-separator", class))
}

#[component]
pub fn DropdownMenuShortcut(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let class = merged("cn-dropdown-menu-shortcut", class);
    view! { <span data-slot="dropdown-menu-shortcut" class=move || class.get()>{children.map(|c| c())}</span> }
}
