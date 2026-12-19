// @generated par tools/codegen/port.mjs depuis registry/bases/base/ui/marker.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.
use crate::As;
use crate::cn;
use leptos::prelude::*;

/// Valeurs de `MarkerVariant`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkerVariant {
    Default,
    Separator,
    Border,
}

impl MarkerVariant {
    pub const ALL: &'static [Self] = &[Self::Default, Self::Separator, Self::Border];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Separator => "separator",
            Self::Border => "border",
        }
    }
}

/// Classes de base et de variantes (équivalent de `markerVariants`), avant fusion.
pub fn marker_variants(variant: Option<MarkerVariant>) -> String {
    let variant = match variant {
        Some(MarkerVariant::Default) => "cn-marker-variant-default",
        Some(MarkerVariant::Separator) => "cn-marker-variant-separator",
        Some(MarkerVariant::Border) => "cn-marker-variant-border",
        None => "",
    };
    ["cn-marker group/marker relative flex w-full items-center", variant].join(" ")
}

#[component]
pub fn Marker(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] variant: MaybeProp<MarkerVariant>,
    /// Remplace l'élément HTML rendu, par exemple `As::a().attr("href", "/")`.
    #[prop(into, optional)]
    render: Option<As>,
    #[prop(default = "marker")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    render
        .unwrap_or_else(As::div)
        .slot(data_slot)
        .class(Signal::derive(move || {
            cn!(marker_variants(Some(variant.get().unwrap_or(MarkerVariant::Default))), class.get().unwrap_or_default())
        }))
        .attrs([(
            "data-variant",
            Signal::derive(move || {
                Some(variant.get().unwrap_or(MarkerVariant::Default)).map(|v| v.as_str().to_string())
            }),
        )])
        .view(children)
}

#[component]
pub fn MarkerIcon(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "marker-icon")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <span data-slot=data_slot aria-hidden="true" class=move || cn!("cn-marker-icon shrink-0", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </span>
        }
}

#[component]
pub fn MarkerContent(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "marker-content")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <span data-slot=data_slot class=move || cn!("cn-marker-content min-w-0 wrap-break-word", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </span>
        }
}
