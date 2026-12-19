// @generated par tools/codegen/port.mjs depuis registry/bases/base/ui/label.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.
use crate::cn;
use leptos::prelude::*;

#[component]
pub fn Label(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Identifiant du champ décrit par ce libellé.
    #[prop(into, optional)]
    html_for: MaybeProp<String>,
    #[prop(default = "label")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <label data-slot=data_slot class=move || cn!("cn-label flex items-center select-none group-data-[disabled=true]:pointer-events-none peer-disabled:cursor-not-allowed", class.get().unwrap_or_default()) for=move || html_for.get()>
    {children.map(|c| c())}
    </label>
        }
}
