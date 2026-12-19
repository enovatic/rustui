// @generated par tools/codegen/port.mjs depuis registry/bases/base/ui/alert.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.
use crate::cn;
use leptos::prelude::*;

/// Valeurs de `ShadcnAlertVariant`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ShadcnAlertVariant {
    #[default]
    Default,
    Destructive,
}

impl ShadcnAlertVariant {
    pub const ALL: &'static [Self] = &[Self::Default, Self::Destructive];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Destructive => "destructive",
        }
    }
}

/// Classes de base et de variantes (équivalent de `shadcnAlertVariants`), avant fusion.
pub fn shadcn_alert_variants(variant: Option<ShadcnAlertVariant>) -> String {
    let variant = match variant.unwrap_or_default() {
        ShadcnAlertVariant::Default => "cn-alert-variant-default",
        ShadcnAlertVariant::Destructive => "cn-alert-variant-destructive",
    };
    ["cn-alert group/alert relative w-full", variant].join(" ")
}

#[component]
pub fn ShadcnAlert(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] variant: MaybeProp<ShadcnAlertVariant>,
    #[prop(default = "alert")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot role="alert" class=move || cn!(shadcn_alert_variants(variant.get()), class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn ShadcnAlertTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "alert-title")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-alert-title [&_a]:underline [&_a]:underline-offset-3 [&_a]:hover:text-foreground", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn ShadcnAlertDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "alert-description")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-alert-description [&_a]:underline [&_a]:underline-offset-3 [&_a]:hover:text-foreground", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn ShadcnAlertAction(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "alert-action")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-alert-action", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}
