// @generated par tools/codegen/port.mjs depuis registry/bases/base/ui/kbd.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.
use crate::cn;
use leptos::prelude::*;

#[component]
pub fn Kbd(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "kbd")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <kbd data-slot=data_slot class=move || cn!("cn-kbd pointer-events-none inline-flex items-center justify-center select-none", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </kbd>
        }
}

#[component]
pub fn KbdGroup(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "kbd-group")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <kbd data-slot=data_slot class=move || cn!("cn-kbd-group inline-flex items-center", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </kbd>
        }
}
