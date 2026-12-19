// @generated par tools/codegen/port.mjs depuis registry/bases/base/ui/command.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.
use crate::cn;
use leptos::prelude::*;

#[component]
pub fn CommandShortcut(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "command-shortcut")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <span data-slot=data_slot class=move || cn!("cn-command-shortcut", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </span>
        }
}
