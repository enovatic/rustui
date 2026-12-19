// @generated par tools/codegen/port.mjs depuis registry/bases/base/ui/bubble.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.
use crate::As;
use crate::cn;
use leptos::prelude::*;

/// Valeurs de `BubbleVariant`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum BubbleVariant {
    #[default]
    Default,
    Secondary,
    Muted,
    Tinted,
    Outline,
    Ghost,
    Destructive,
}

impl BubbleVariant {
    pub const ALL: &'static [Self] =
        &[Self::Default, Self::Secondary, Self::Muted, Self::Tinted, Self::Outline, Self::Ghost, Self::Destructive];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Secondary => "secondary",
            Self::Muted => "muted",
            Self::Tinted => "tinted",
            Self::Outline => "outline",
            Self::Ghost => "ghost",
            Self::Destructive => "destructive",
        }
    }
}

/// Valeurs de `BubbleReactionsSide`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum BubbleReactionsSide {
    Top,
    #[default]
    Bottom,
}

impl BubbleReactionsSide {
    pub const ALL: &'static [Self] = &[Self::Top, Self::Bottom];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Bottom => "bottom",
        }
    }
}

/// Valeurs de `BubbleReactionsAlign`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum BubbleReactionsAlign {
    Start,
    #[default]
    End,
}

impl BubbleReactionsAlign {
    pub const ALL: &'static [Self] = &[Self::Start, Self::End];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::End => "end",
        }
    }
}

/// Valeurs de `BubbleAlign`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BubbleAlign {
    Start,
    End,
}

impl BubbleAlign {
    pub const ALL: &'static [Self] = &[Self::Start, Self::End];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::End => "end",
        }
    }
}

/// Classes de base et de variantes (équivalent de `bubbleVariants`), avant fusion.
pub fn bubble_variants(variant: Option<BubbleVariant>) -> String {
    let variant = match variant.unwrap_or_default() {
        BubbleVariant::Default => "cn-bubble-variant-default",
        BubbleVariant::Secondary => "cn-bubble-variant-secondary",
        BubbleVariant::Muted => "cn-bubble-variant-muted",
        BubbleVariant::Tinted => "cn-bubble-variant-tinted",
        BubbleVariant::Outline => "cn-bubble-variant-outline",
        BubbleVariant::Ghost => "cn-bubble-variant-ghost",
        BubbleVariant::Destructive => "cn-bubble-variant-destructive",
    };
    ["cn-bubble group/bubble relative flex w-fit min-w-0 flex-col", variant].join(" ")
}

/// Classes de base et de variantes (équivalent de `bubbleReactionsVariants`), avant fusion.
pub fn bubble_reactions_variants(side: Option<BubbleReactionsSide>, align: Option<BubbleReactionsAlign>) -> String {
    let side = match side.unwrap_or_default() {
        BubbleReactionsSide::Top => "cn-bubble-reactions-side-top",
        BubbleReactionsSide::Bottom => "cn-bubble-reactions-side-bottom",
    };
    let align = match align.unwrap_or_default() {
        BubbleReactionsAlign::Start => "cn-bubble-reactions-align-start",
        BubbleReactionsAlign::End => "cn-bubble-reactions-align-end",
    };
    ["cn-bubble-reactions absolute z-10 flex w-fit items-center justify-center", side, align].join(" ")
}

#[component]
pub fn BubbleGroup(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "bubble-group")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-bubble-group flex min-w-0 flex-col", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn Bubble(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] variant: MaybeProp<BubbleVariant>,
    #[prop(into, optional)] align: MaybeProp<BubbleAlign>,
    #[prop(default = "bubble")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot data-variant=move || Some(variant.get().unwrap_or(BubbleVariant::Default)).map(|v| v.as_str()) data-align=move || Some(align.get().unwrap_or(BubbleAlign::Start)).map(|v| v.as_str()) class=move || cn!(bubble_variants(Some(variant.get().unwrap_or(BubbleVariant::Default))), class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn BubbleContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Remplace l'élément HTML rendu, par exemple `As::a().attr("href", "/")`.
    #[prop(into, optional)]
    render: Option<As>,
    #[prop(default = "bubble-content")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    render
        .unwrap_or_else(As::div)
        .slot(data_slot)
        .class(Signal::derive(move || cn!("cn-bubble-content w-fit max-w-full min-w-0 overflow-hidden wrap-break-word [button]:text-left [button,a]:transition-colors", class.get().unwrap_or_default())))
        .attrs([])
        .view(children)
}

#[component]
pub fn BubbleReactions(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] side: MaybeProp<BubbleReactionsSide>,
    #[prop(into, optional)] align: MaybeProp<BubbleReactionsAlign>,
    #[prop(default = "bubble-reactions")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot data-align=move || Some(align.get().unwrap_or(BubbleReactionsAlign::End)).map(|v| v.as_str()) data-side=move || Some(side.get().unwrap_or(BubbleReactionsSide::Bottom)).map(|v| v.as_str()) class=move || cn!(bubble_reactions_variants(Some(side.get().unwrap_or(BubbleReactionsSide::Bottom)), Some(align.get().unwrap_or(BubbleReactionsAlign::End))), class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}
