// @generated par tools/codegen/port.mjs depuis registry/bases/base/ui/alert-dialog.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.
use crate::cn;
use leptos::prelude::*;

#[component]
pub fn AlertDialogHeader(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "alert-dialog-header")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-alert-dialog-header", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn AlertDialogFooter(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "alert-dialog-footer")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-alert-dialog-footer flex flex-col-reverse gap-2 group-data-[size=sm]/alert-dialog-content:grid group-data-[size=sm]/alert-dialog-content:grid-cols-2 sm:flex-row sm:justify-end", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn AlertDialogMedia(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "alert-dialog-media")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-alert-dialog-media", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}
