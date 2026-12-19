// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/reui/alert.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.
use crate::cn;
use leptos::prelude::*;

/// Valeurs de `AlertVariant`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AlertVariant {
    #[default]
    Default,
    Destructive,
    Info,
    Success,
    Warning,
    Invert,
}

impl AlertVariant {
    pub const ALL: &'static [Self] =
        &[Self::Default, Self::Destructive, Self::Info, Self::Success, Self::Warning, Self::Invert];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Destructive => "destructive",
            Self::Info => "info",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Invert => "invert",
        }
    }
}

/// Classes de base et de variantes (équivalent de `alertVariants`), avant fusion.
pub fn alert_variants(variant: Option<AlertVariant>) -> String {
    let variant = match variant.unwrap_or_default() {
        AlertVariant::Default => "bg-card text-card-foreground",
        AlertVariant::Destructive => "border-destructive/30 bg-destructive/4 [&>svg]:text-destructive",
        AlertVariant::Info => "border-info/30 bg-info/4 [&>svg]:text-info",
        AlertVariant::Success => "border-success/30 bg-success/4 [&>svg]:text-success",
        AlertVariant::Warning => "border-warning/30 bg-warning/4 [&>svg]:text-warning",
        AlertVariant::Invert => {
            "border-invert bg-invert text-invert-foreground [&_[data-slot=alert-description]]:text-invert-foreground/70"
        }
    };
    ["relative w-full text-sm border has-[>svg]:grid-cols-[calc(var(--spacing)*3)_1fr] grid-cols-[0_1fr] grid gap-y-0.5 items-center [&>svg:not([class*=size-])]:size-4 has-[>[data-slot=alert-title]+[data-slot=alert-description]]:[&_[data-slot=alert-action]]:sm:row-end-3 has-[>[data-slot=alert-title]+[data-slot=alert-description]]:items-start has-[>[data-slot=alert-title]+[data-slot=alert-description]]:[&_svg]:translate-y-0.5 style-vega:rounded-lg style-nova:rounded-lg style-maia:rounded-lg style-lyra:rounded-none style-mira:rounded-lg style-luma:rounded-2xl style-rhea:rounded-2xl style-sera:rounded-none px-3 py-2.5 has-[>svg]:gap-x-2.5", variant].join(" ")
}

#[component]
pub fn Alert(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] variant: MaybeProp<AlertVariant>,
    #[prop(default = "alert")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot role="alert" class=move || cn!(alert_variants(variant.get()), class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn AlertTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "alert-title")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("col-start-2 line-clamp-1 min-h-4 font-medium tracking-tight", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn AlertDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "alert-description")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("text-muted-foreground col-start-2 grid justify-items-start gap-1 text-sm [&_p]:leading-relaxed", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn AlertAction(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "alert-action")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("flex gap-1.5 max-sm:col-start-2 max-sm:mt-2 max-sm:justify-start sm:col-start-3 sm:row-start-1 sm:justify-end sm:self-center", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}
