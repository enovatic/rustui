// @generated par tools/codegen/port.mjs depuis registry/bases/base/ui/item.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.
use crate::As;
use crate::cn;
use leptos::prelude::*;

/// Valeurs de `ItemVariant`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ItemVariant {
    #[default]
    Default,
    Outline,
    Muted,
}

impl ItemVariant {
    pub const ALL: &'static [Self] = &[Self::Default, Self::Outline, Self::Muted];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Outline => "outline",
            Self::Muted => "muted",
        }
    }
}

/// Valeurs de `ItemSize`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ItemSize {
    #[default]
    Default,
    Sm,
    Xs,
}

impl ItemSize {
    pub const ALL: &'static [Self] = &[Self::Default, Self::Sm, Self::Xs];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
            Self::Xs => "xs",
        }
    }
}

/// Valeurs de `ItemMediaVariant`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ItemMediaVariant {
    #[default]
    Default,
    Icon,
    Image,
}

impl ItemMediaVariant {
    pub const ALL: &'static [Self] = &[Self::Default, Self::Icon, Self::Image];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Icon => "icon",
            Self::Image => "image",
        }
    }
}

/// Classes de base et de variantes (équivalent de `itemVariants`), avant fusion.
pub fn item_variants(variant: Option<ItemVariant>, size: Option<ItemSize>) -> String {
    let variant = match variant.unwrap_or_default() {
        ItemVariant::Default => "cn-item-variant-default",
        ItemVariant::Outline => "cn-item-variant-outline",
        ItemVariant::Muted => "cn-item-variant-muted",
    };
    let size = match size.unwrap_or_default() {
        ItemSize::Default => "cn-item-size-default",
        ItemSize::Sm => "cn-item-size-sm",
        ItemSize::Xs => "cn-item-size-xs",
    };
    ["cn-item group/item flex w-full flex-wrap items-center transition-colors duration-100 outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 [a]:transition-colors", variant, size].join(" ")
}

/// Classes de base et de variantes (équivalent de `itemMediaVariants`), avant fusion.
pub fn item_media_variants(variant: Option<ItemMediaVariant>) -> String {
    let variant = match variant.unwrap_or_default() {
        ItemMediaVariant::Default => "cn-item-media-variant-default",
        ItemMediaVariant::Icon => "cn-item-media-variant-icon",
        ItemMediaVariant::Image => "cn-item-media-variant-image",
    };
    ["cn-item-media flex shrink-0 items-center justify-center [&_svg]:pointer-events-none", variant].join(" ")
}

#[component]
pub fn ItemGroup(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "item-group")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div role="list" data-slot=data_slot class=move || cn!("cn-item-group group/item-group flex w-full flex-col", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn Item(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] variant: MaybeProp<ItemVariant>,
    #[prop(into, optional)] size: MaybeProp<ItemSize>,
    /// Remplace l'élément HTML rendu, par exemple `As::a().attr("href", "/")`.
    #[prop(into, optional)]
    render: Option<As>,
    #[prop(default = "item")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    render
        .unwrap_or_else(As::div)
        .slot(data_slot)
        .class(Signal::derive(move || {
            cn!(
                item_variants(
                    Some(variant.get().unwrap_or(ItemVariant::Default)),
                    Some(size.get().unwrap_or(ItemSize::Default))
                ),
                class.get().unwrap_or_default()
            )
        }))
        .attrs([
            (
                "data-variant",
                Signal::derive(move || {
                    Some(variant.get().unwrap_or(ItemVariant::Default)).map(|v| v.as_str().to_string())
                }),
            ),
            (
                "data-size",
                Signal::derive(move || Some(size.get().unwrap_or(ItemSize::Default)).map(|v| v.as_str().to_string())),
            ),
        ])
        .view(children)
}

#[component]
pub fn ItemMedia(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] variant: MaybeProp<ItemMediaVariant>,
    #[prop(default = "item-media")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot data-variant=move || Some(variant.get().unwrap_or(ItemMediaVariant::Default)).map(|v| v.as_str()) class=move || cn!(item_media_variants(Some(variant.get().unwrap_or(ItemMediaVariant::Default))), class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn ItemContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "item-content")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-item-content flex flex-1 flex-col [&+[data-slot=item-content]]:flex-none", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn ItemTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "item-title")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-item-title line-clamp-1 flex w-fit items-center", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn ItemDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "item-description")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <p data-slot=data_slot class=move || cn!("cn-item-description line-clamp-2 font-normal [&>a]:underline [&>a]:underline-offset-4 [&>a:hover]:text-primary", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </p>
        }
}

#[component]
pub fn ItemActions(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "item-actions")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-item-actions flex items-center", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn ItemHeader(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "item-header")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-item-header flex basis-full items-center justify-between", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn ItemFooter(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "item-footer")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-item-footer flex basis-full items-center justify-between", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}
