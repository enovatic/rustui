// @generated par tools/codegen/port.mjs depuis registry/bases/base/ui/badge.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.
use crate::As;
use crate::cn;
use leptos::prelude::*;

/// Valeurs de `ShadcnBadgeVariant`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ShadcnBadgeVariant {
    #[default]
    Default,
    Secondary,
    Destructive,
    Outline,
    Ghost,
    Link,
}

impl ShadcnBadgeVariant {
    pub const ALL: &'static [Self] =
        &[Self::Default, Self::Secondary, Self::Destructive, Self::Outline, Self::Ghost, Self::Link];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Secondary => "secondary",
            Self::Destructive => "destructive",
            Self::Outline => "outline",
            Self::Ghost => "ghost",
            Self::Link => "link",
        }
    }
}

/// Classes de base et de variantes (équivalent de `shadcnBadgeVariants`), avant fusion.
pub fn shadcn_badge_variants(variant: Option<ShadcnBadgeVariant>) -> String {
    let variant = match variant.unwrap_or_default() {
        ShadcnBadgeVariant::Default => "cn-badge-variant-default",
        ShadcnBadgeVariant::Secondary => "cn-badge-variant-secondary",
        ShadcnBadgeVariant::Destructive => "cn-badge-variant-destructive",
        ShadcnBadgeVariant::Outline => "cn-badge-variant-outline",
        ShadcnBadgeVariant::Ghost => "cn-badge-variant-ghost",
        ShadcnBadgeVariant::Link => "cn-badge-variant-link",
    };
    ["cn-badge group/badge inline-flex w-fit shrink-0 items-center justify-center overflow-hidden whitespace-nowrap focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 aria-invalid:border-destructive aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 [&>svg]:pointer-events-none", variant].join(" ")
}

#[component]
pub fn ShadcnBadge(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] variant: MaybeProp<ShadcnBadgeVariant>,
    /// Remplace l'élément HTML rendu, par exemple `As::a().attr("href", "/")`.
    #[prop(into, optional)]
    render: Option<As>,
    #[prop(default = "badge")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    render
        .unwrap_or_else(As::span)
        .slot(data_slot)
        .class(Signal::derive(move || {
            cn!(
                shadcn_badge_variants(Some(variant.get().unwrap_or(ShadcnBadgeVariant::Default))),
                class.get().unwrap_or_default()
            )
        }))
        .attrs([(
            "data-variant",
            Signal::derive(move || {
                Some(variant.get().unwrap_or(ShadcnBadgeVariant::Default)).map(|v| v.as_str().to_string())
            }),
        )])
        .view(children)
}
