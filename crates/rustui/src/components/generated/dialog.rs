// @generated par tools/codegen/port.mjs depuis registry/bases/base/ui/dialog.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.
use crate::cn;
use leptos::prelude::*;

#[component]
pub fn DialogHeader(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "dialog-header")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-dialog-header flex flex-col", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}
