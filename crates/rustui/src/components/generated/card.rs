// @generated par tools/codegen/port.mjs depuis registry/bases/base/ui/card.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.
use crate::cn;
use leptos::prelude::*;

/// Valeurs de `CardSize`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardSize {
    Default,
    Sm,
}

impl CardSize {
    pub const ALL: &'static [Self] = &[Self::Default, Self::Sm];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
        }
    }
}

#[component]
pub fn Card(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] size: MaybeProp<CardSize>,
    #[prop(default = "card")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot data-size=move || Some(size.get().unwrap_or(CardSize::Default)).map(|v| v.as_str()) class=move || cn!("cn-card group/card flex flex-col", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn CardHeader(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "card-header")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-card-header group/card-header @container/card-header grid auto-rows-min items-start has-data-[slot=card-action]:grid-cols-[1fr_auto] has-data-[slot=card-description]:grid-rows-[auto_auto]", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn CardTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "card-title")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-card-title cn-font-heading", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn CardDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "card-description")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-card-description", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn CardAction(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "card-action")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-card-action col-start-2 row-span-2 row-start-1 self-start justify-self-end", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn CardContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "card-content")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-card-content", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn CardFooter(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "card-footer")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-card-footer flex items-center", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}
