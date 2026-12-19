// @generated par tools/codegen/port.mjs depuis registry/bases/base/ui/pagination.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.
use crate::cn;
use crate::icons::{Icon, lucide};
use leptos::prelude::*;

#[component]
pub fn Pagination(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "pagination")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <nav role="navigation" aria-label="pagination" data-slot=data_slot class=move || cn!("cn-pagination mx-auto flex w-full justify-center", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </nav>
        }
}

#[component]
pub fn PaginationContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "pagination-content")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <ul data-slot=data_slot class=move || cn!("cn-pagination-content flex items-center", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </ul>
        }
}

#[component]
pub fn PaginationItem(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "pagination-item")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <li data-slot=data_slot class=move || class.get()>
    {children.map(|c| c())}
    </li>
        }
}

#[component]
pub fn PaginationEllipsis(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "pagination-ellipsis")] data_slot: &'static str,
) -> impl IntoView {
    view! {
    <span aria-hidden="true" data-slot=data_slot class=move || cn!("cn-pagination-ellipsis flex items-center justify-center", class.get().unwrap_or_default())>
    <Icon icon=lucide::MORE_HORIZONTAL_ICON />
    <span class="sr-only">
    "More pages"
    </span>
    </span>
        }
}
