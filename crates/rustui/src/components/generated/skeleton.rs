// @generated par tools/codegen/port.mjs depuis registry/bases/base/ui/skeleton.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.
use crate::cn;
use leptos::prelude::*;

#[component]
pub fn Skeleton(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "skeleton")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-skeleton animate-pulse", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}
