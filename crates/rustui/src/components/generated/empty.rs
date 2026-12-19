// @generated par tools/codegen/port.mjs depuis registry/bases/base/ui/empty.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.
use crate::cn;
use leptos::prelude::*;

/// Valeurs de `EmptyMediaVariant`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum EmptyMediaVariant {
    #[default]
    Default,
    Icon,
}

impl EmptyMediaVariant {
    pub const ALL: &'static [Self] = &[Self::Default, Self::Icon];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Icon => "icon",
        }
    }
}

/// Classes de base et de variantes (équivalent de `emptyMediaVariants`), avant fusion.
pub fn empty_media_variants(variant: Option<EmptyMediaVariant>) -> String {
    let variant = match variant.unwrap_or_default() {
        EmptyMediaVariant::Default => "cn-empty-media-default",
        EmptyMediaVariant::Icon => "cn-empty-media-icon",
    };
    ["cn-empty-media flex shrink-0 items-center justify-center [&_svg]:pointer-events-none [&_svg]:shrink-0", variant]
        .join(" ")
}

#[component]
pub fn Empty(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "empty")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-empty flex w-full min-w-0 flex-1 flex-col items-center justify-center text-center text-balance", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn EmptyHeader(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "empty-header")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-empty-header flex max-w-sm flex-col items-center", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn EmptyMedia(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] variant: MaybeProp<EmptyMediaVariant>,
    #[prop(default = "empty-icon")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot data-variant=move || Some(variant.get().unwrap_or(EmptyMediaVariant::Default)).map(|v| v.as_str()) class=move || cn!(empty_media_variants(Some(variant.get().unwrap_or(EmptyMediaVariant::Default))), class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn EmptyTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "empty-title")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-empty-title cn-font-heading", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn EmptyDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "empty-description")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-empty-description text-muted-foreground [&>a]:underline [&>a]:underline-offset-4 [&>a:hover]:text-primary", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn EmptyContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "empty-content")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-empty-content flex w-full max-w-sm min-w-0 flex-col items-center text-balance", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}
