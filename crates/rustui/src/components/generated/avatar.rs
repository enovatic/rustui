// @generated par tools/codegen/port.mjs depuis registry/bases/base/ui/avatar.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.
use crate::cn;
use leptos::prelude::*;

#[component]
pub fn AvatarBadge(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "avatar-badge")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <span data-slot=data_slot class=move || cn!("cn-avatar-badge absolute right-0 bottom-0 z-10 inline-flex items-center justify-center rounded-full bg-blend-color ring-2 select-none", "group-data-[size=sm]/avatar:size-2 group-data-[size=sm]/avatar:[&>svg]:hidden", "group-data-[size=default]/avatar:size-2.5 group-data-[size=default]/avatar:[&>svg]:size-2", "group-data-[size=lg]/avatar:size-3 group-data-[size=lg]/avatar:[&>svg]:size-2", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </span>
        }
}

#[component]
pub fn AvatarGroup(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "avatar-group")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-avatar-group group/avatar-group flex -space-x-2 *:data-[slot=avatar]:ring-2 *:data-[slot=avatar]:ring-background", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn AvatarGroupCount(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "avatar-group-count")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-avatar-group-count relative flex shrink-0 items-center justify-center ring-2 ring-background", "", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}
