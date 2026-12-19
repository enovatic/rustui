// @generated par tools/codegen/port.mjs depuis registry/bases/base/ui/sidebar.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.
use super::super::{Input, Separator};
use crate::As;
use crate::cn;
use leptos::prelude::*;

/// Valeurs de `SidebarMenuButtonVariant`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SidebarMenuButtonVariant {
    #[default]
    Default,
    Outline,
}

impl SidebarMenuButtonVariant {
    pub const ALL: &'static [Self] = &[Self::Default, Self::Outline];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Outline => "outline",
        }
    }
}

/// Valeurs de `SidebarMenuButtonSize`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SidebarMenuButtonSize {
    #[default]
    Default,
    Sm,
    Lg,
}

impl SidebarMenuButtonSize {
    pub const ALL: &'static [Self] = &[Self::Default, Self::Sm, Self::Lg];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
            Self::Lg => "lg",
        }
    }
}

/// Valeurs de `SidebarMenuSubButtonSize`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarMenuSubButtonSize {
    Sm,
    Md,
}

impl SidebarMenuSubButtonSize {
    pub const ALL: &'static [Self] = &[Self::Sm, Self::Md];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Md => "md",
        }
    }
}

/// Classes de base et de variantes (équivalent de `sidebarMenuButtonVariants`), avant fusion.
pub fn sidebar_menu_button_variants(
    variant: Option<SidebarMenuButtonVariant>,
    size: Option<SidebarMenuButtonSize>,
) -> String {
    let variant = match variant.unwrap_or_default() {
        SidebarMenuButtonVariant::Default => "cn-sidebar-menu-button-variant-default",
        SidebarMenuButtonVariant::Outline => "cn-sidebar-menu-button-variant-outline",
    };
    let size = match size.unwrap_or_default() {
        SidebarMenuButtonSize::Default => "cn-sidebar-menu-button-size-default",
        SidebarMenuButtonSize::Sm => "cn-sidebar-menu-button-size-sm",
        SidebarMenuButtonSize::Lg => "cn-sidebar-menu-button-size-lg",
    };
    ["cn-sidebar-menu-button peer/menu-button group/menu-button flex w-full items-center overflow-hidden outline-hidden disabled:pointer-events-none disabled:opacity-50 aria-disabled:pointer-events-none aria-disabled:opacity-50 [&_svg]:size-4 [&_svg]:shrink-0 [&>span:last-child]:truncate", variant, size].join(" ")
}

#[component]
pub fn SidebarInset(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "sidebar-inset")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <main data-slot=data_slot class=move || cn!("cn-sidebar-inset relative flex w-full flex-1 flex-col", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </main>
        }
}

#[component]
pub fn SidebarInput(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "sidebar-input")] data_slot: &'static str,
) -> impl IntoView {
    view! {
    <Input data_slot=data_slot attr:data-sidebar="input" class=Signal::derive(move || cn!("cn-sidebar-input", class.get().unwrap_or_default())) />
        }
}

#[component]
pub fn SidebarHeader(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "sidebar-header")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot data-sidebar="header" class=move || cn!("cn-sidebar-header flex flex-col", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn SidebarFooter(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "sidebar-footer")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot data-sidebar="footer" class=move || cn!("cn-sidebar-footer flex flex-col", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn SidebarSeparator(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "sidebar-separator")] data_slot: &'static str,
) -> impl IntoView {
    view! {
    <Separator data_slot=data_slot attr:data-sidebar="separator" class=Signal::derive(move || cn!("cn-sidebar-separator w-auto", class.get().unwrap_or_default())) />
        }
}

#[component]
pub fn SidebarContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "sidebar-content")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot data-sidebar="content" class=move || cn!("cn-sidebar-content flex min-h-0 flex-1 flex-col overflow-auto group-data-[collapsible=icon]:overflow-hidden", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn SidebarGroup(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "sidebar-group")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot data-sidebar="group" class=move || cn!("cn-sidebar-group relative flex w-full min-w-0 flex-col", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn SidebarGroupLabel(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Remplace l'élément HTML rendu, par exemple `As::a().attr("href", "/")`.
    #[prop(into, optional)]
    render: Option<As>,
    #[prop(default = "sidebar-group-label")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    render
        .unwrap_or_else(As::div)
        .slot(data_slot)
        .class(Signal::derive(move || {
            cn!(
                "cn-sidebar-group-label flex shrink-0 items-center outline-hidden [&>svg]:shrink-0",
                class.get().unwrap_or_default()
            )
        }))
        .attrs([("data-sidebar", Signal::stored(Some("group-label".to_string())))])
        .view(children)
}

#[component]
pub fn SidebarGroupAction(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Remplace l'élément HTML rendu, par exemple `As::a().attr("href", "/")`.
    #[prop(into, optional)]
    render: Option<As>,
    #[prop(default = "sidebar-group-action")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    render
        .unwrap_or_else(As::button)
        .slot(data_slot)
        .class(Signal::derive(move || cn!("cn-sidebar-group-action flex aspect-square items-center justify-center outline-hidden transition-transform group-data-[collapsible=icon]:hidden after:absolute after:-inset-2 md:after:hidden [&>svg]:shrink-0", class.get().unwrap_or_default())))
        .attrs([("data-sidebar", Signal::stored(Some("group-action".to_string())))])
        .view(children)
}

#[component]
pub fn SidebarGroupContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "sidebar-group-content")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot data-sidebar="group-content" class=move || cn!("cn-sidebar-group-content w-full", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn SidebarMenu(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "sidebar-menu")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <ul data-slot=data_slot data-sidebar="menu" class=move || cn!("cn-sidebar-menu flex w-full min-w-0 flex-col", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </ul>
        }
}

#[component]
pub fn SidebarMenuItem(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "sidebar-menu-item")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <li data-slot=data_slot data-sidebar="menu-item" class=move || cn!("group/menu-item relative", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </li>
        }
}

#[component]
pub fn SidebarMenuAction(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] show_on_hover: MaybeProp<bool>,
    /// Remplace l'élément HTML rendu, par exemple `As::a().attr("href", "/")`.
    #[prop(into, optional)]
    render: Option<As>,
    #[prop(default = "sidebar-menu-action")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    render
        .unwrap_or_else(As::button)
        .slot(data_slot)
        .class(Signal::derive(move || cn!("cn-sidebar-menu-action flex items-center justify-center outline-hidden transition-transform group-data-[collapsible=icon]:hidden after:absolute after:-inset-2 md:after:hidden [&>svg]:shrink-0", if show_on_hover.get().unwrap_or(false) { "group-focus-within/menu-item:opacity-100 group-hover/menu-item:opacity-100 peer-data-active/menu-button:text-sidebar-accent-foreground aria-expanded:opacity-100 md:opacity-0" } else { "" }, class.get().unwrap_or_default())))
        .attrs([("data-sidebar", Signal::stored(Some("menu-action".to_string())))])
        .view(children)
}

#[component]
pub fn SidebarMenuBadge(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "sidebar-menu-badge")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot data-sidebar="menu-badge" class=move || cn!("cn-sidebar-menu-badge flex items-center justify-center tabular-nums select-none group-data-[collapsible=icon]:hidden", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn SidebarMenuSub(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "sidebar-menu-sub")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <ul data-slot=data_slot data-sidebar="menu-sub" class=move || cn!("cn-sidebar-menu-sub flex min-w-0 flex-col", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </ul>
        }
}

#[component]
pub fn SidebarMenuSubItem(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "sidebar-menu-sub-item")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <li data-slot=data_slot data-sidebar="menu-sub-item" class=move || cn!("group/menu-sub-item relative", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </li>
        }
}

#[component]
pub fn SidebarMenuSubButton(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] size: MaybeProp<SidebarMenuSubButtonSize>,
    #[prop(into, optional)] is_active: MaybeProp<bool>,
    /// Remplace l'élément HTML rendu, par exemple `As::a().attr("href", "/")`.
    #[prop(into, optional)]
    render: Option<As>,
    #[prop(default = "sidebar-menu-sub-button")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    render
        .unwrap_or_else(As::a)
        .slot(data_slot)
        .class(Signal::derive(move || cn!("cn-sidebar-menu-sub-button flex min-w-0 -translate-x-px items-center overflow-hidden outline-hidden group-data-[collapsible=icon]:hidden disabled:pointer-events-none disabled:opacity-50 aria-disabled:pointer-events-none aria-disabled:opacity-50 [&>span:last-child]:truncate [&>svg]:shrink-0", class.get().unwrap_or_default())))
        .attrs([("data-sidebar", Signal::stored(Some("menu-sub-button".to_string()))), ("data-size", Signal::derive(move || Some(size.get().unwrap_or(SidebarMenuSubButtonSize::Md)).map(|v| v.as_str().to_string()))), ("data-active", Signal::derive(move || Some(is_active.get().unwrap_or(false)).unwrap_or(false).then(String::new)))])
        .view(children)
}
