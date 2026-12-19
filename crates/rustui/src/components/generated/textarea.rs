// @generated par tools/codegen/port.mjs depuis registry/bases/base/ui/textarea.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.
use crate::cn;
use leptos::prelude::*;

#[component]
pub fn Textarea(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "textarea")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <textarea data-slot=data_slot class=move || cn!("cn-textarea flex field-sizing-content min-h-16 w-full outline-none placeholder:text-muted-foreground disabled:cursor-not-allowed disabled:opacity-50", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </textarea>
        }
}
