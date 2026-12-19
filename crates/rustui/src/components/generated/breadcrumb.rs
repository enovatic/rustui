// @generated par tools/codegen/port.mjs depuis registry/bases/base/ui/breadcrumb.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.
use crate::As;
use crate::cn;
use crate::icons::{Icon, lucide};
use leptos::prelude::*;

#[component]
pub fn Breadcrumb(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "breadcrumb")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <nav aria-label="breadcrumb" data-slot=data_slot class=move || cn!("cn-breadcrumb", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </nav>
        }
}

#[component]
pub fn BreadcrumbList(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "breadcrumb-list")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <ol data-slot=data_slot class=move || cn!("cn-breadcrumb-list flex flex-wrap items-center wrap-break-word", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </ol>
        }
}

#[component]
pub fn BreadcrumbItem(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "breadcrumb-item")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <li data-slot=data_slot class=move || cn!("cn-breadcrumb-item inline-flex items-center", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </li>
        }
}

#[component]
pub fn BreadcrumbLink(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Remplace l'élément HTML rendu, par exemple `As::a().attr("href", "/")`.
    #[prop(into, optional)]
    render: Option<As>,
    #[prop(default = "breadcrumb-link")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    render
        .unwrap_or_else(As::a)
        .slot(data_slot)
        .class(Signal::derive(move || cn!("cn-breadcrumb-link", class.get().unwrap_or_default())))
        .attrs([])
        .view(children)
}

#[component]
pub fn BreadcrumbPage(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "breadcrumb-page")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <span data-slot=data_slot role="link" aria-disabled="true" aria-current="page" class=move || cn!("cn-breadcrumb-page", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </span>
        }
}

#[component]
pub fn BreadcrumbEllipsis(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "breadcrumb-ellipsis")] data_slot: &'static str,
) -> impl IntoView {
    view! {
    <span data-slot=data_slot role="presentation" aria-hidden="true" class=move || cn!("cn-breadcrumb-ellipsis flex items-center justify-center", class.get().unwrap_or_default())>
    <Icon icon=lucide::MORE_HORIZONTAL_ICON />
    <span class="sr-only">
    "More"
    </span>
    </span>
        }
}
