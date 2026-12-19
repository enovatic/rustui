// @generated par tools/codegen/port.mjs depuis registry/bases/base/ui/sheet.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.
use crate::cn;
use leptos::prelude::*;

#[component]
pub fn SheetHeader(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "sheet-header")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-sheet-header flex flex-col", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn SheetFooter(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "sheet-footer")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-sheet-footer mt-auto flex flex-col", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}
