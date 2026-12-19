// @generated par tools/codegen/port.mjs depuis registry/bases/base/ui/table.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.
use crate::cn;
use leptos::prelude::*;

#[component]
pub fn TableHeader(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "table-header")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <thead data-slot=data_slot class=move || cn!("cn-table-header", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </thead>
        }
}

#[component]
pub fn TableBody(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "table-body")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <tbody data-slot=data_slot class=move || cn!("cn-table-body", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </tbody>
        }
}

#[component]
pub fn TableFooter(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "table-footer")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <tfoot data-slot=data_slot class=move || cn!("cn-table-footer", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </tfoot>
        }
}

#[component]
pub fn TableRow(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "table-row")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <tr data-slot=data_slot class=move || cn!("cn-table-row has-aria-expanded:bg-muted/50", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </tr>
        }
}

#[component]
pub fn TableHead(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "table-head")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <th data-slot=data_slot class=move || cn!("cn-table-head", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </th>
        }
}

#[component]
pub fn TableCell(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "table-cell")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <td data-slot=data_slot class=move || cn!("cn-table-cell", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </td>
        }
}

#[component]
pub fn TableCaption(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "table-caption")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <caption data-slot=data_slot class=move || cn!("cn-table-caption", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </caption>
        }
}
