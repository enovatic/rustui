// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/reui/frame.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.
use crate::cn;
use leptos::prelude::*;

/// Valeurs de `FrameVariant`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FrameVariant {
    #[default]
    Default,
    Inverse,
    Ghost,
}

impl FrameVariant {
    pub const ALL: &'static [Self] = &[Self::Default, Self::Inverse, Self::Ghost];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Inverse => "inverse",
            Self::Ghost => "ghost",
        }
    }
}

/// Valeurs de `FrameSpacing`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FrameSpacing {
    Xs,
    Sm,
    #[default]
    Default,
    Lg,
}

impl FrameSpacing {
    pub const ALL: &'static [Self] = &[Self::Xs, Self::Sm, Self::Default, Self::Lg];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Xs => "xs",
            Self::Sm => "sm",
            Self::Default => "default",
            Self::Lg => "lg",
        }
    }
}

/// Classes de base et de variantes (équivalent de `frameVariants`), avant fusion.
pub fn frame_variants(
    variant: Option<FrameVariant>,
    spacing: Option<FrameSpacing>,
    stacked: Option<bool>,
    dense: Option<bool>,
) -> String {
    let variant = match variant.unwrap_or_default() {
        FrameVariant::Default => "border border-[var(--frame-border-color)] bg-clip-padding",
        FrameVariant::Inverse => {
            "[--frame-panel-bg:color-mix(in_oklch,var(--color-muted)_40%,transparent)] border border-[var(--frame-border-color)] bg-background bg-clip-padding"
        }
        FrameVariant::Ghost => "[--frame-panel-radius:calc(var(--frame-radius)-var(--frame-px))]",
    };
    let spacing = match spacing.unwrap_or_default() {
        FrameSpacing::Xs => {
            "[--frame-panel-px-base:--spacing(2)] [--frame-panel-py-base:--spacing(2)] [--frame-panel-header-px-base:--spacing(2)] [--frame-panel-header-py-base:--spacing(0.5)] [--frame-panel-footer-px-base:--spacing(2)] [--frame-panel-footer-py-base:--spacing(0.5)]"
        }
        FrameSpacing::Sm => {
            "[--frame-panel-px-base:--spacing(3)] [--frame-panel-py-base:--spacing(3.5)] [--frame-panel-header-px-base:--spacing(3)] [--frame-panel-header-py-base:--spacing(1.5)] [--frame-panel-footer-px-base:--spacing(3)] [--frame-panel-footer-py-base:--spacing(1.5)]"
        }
        FrameSpacing::Default => {
            "[--frame-panel-px-base:--spacing(4)] [--frame-panel-py-base:--spacing(4)] [--frame-panel-header-px-base:--spacing(4)] [--frame-panel-header-py-base:--spacing(2)] [--frame-panel-footer-px-base:--spacing(4)] [--frame-panel-footer-py-base:--spacing(2)]"
        }
        FrameSpacing::Lg => {
            "[--frame-panel-px-base:--spacing(5)] [--frame-panel-py-base:--spacing(5)] [--frame-panel-header-px-base:--spacing(5)] [--frame-panel-header-py-base:--spacing(2.5)] [--frame-panel-footer-px-base:--spacing(5)] [--frame-panel-footer-py-base:--spacing(2.5)]"
        }
    };
    let stacked = if stacked.unwrap_or(false) {
        "gap-0 *:has-[+[data-slot=frame-panel]]:rounded-b-none *:has-[+[data-slot=frame-panel]]:before:hidden *:[[data-slot=frame-panel]+[data-slot=frame-panel]]:rounded-t-none *:[[data-slot=frame-panel]+[data-slot=frame-panel]]:border-t-0"
    } else {
        "data-[spacing=sm]:*:[[data-slot=frame-panel]+[data-slot=frame-panel]]:mt-0.5 data-[spacing=default]:*:[[data-slot=frame-panel]+[data-slot=frame-panel]]:mt-1 data-[spacing=lg]:*:[[data-slot=frame-panel]+[data-slot=frame-panel]]:mt-2"
    };
    let dense = if dense.unwrap_or(false) {
        "p-0 gap-0 border-[var(--frame-border-color)] [--frame-panel-radius:var(--frame-radius)] [&_[data-slot=frame-panel]]:-mx-px [&_[data-slot=frame-panel]]:before:hidden [&_[data-slot=frame-panel]:last-child]:-mb-px [&:not(:has([data-slot=frame-panel-header]))_[data-slot=frame-panel]:is(:first-child)]:-mt-px"
    } else {
        ""
    };
    ["relative flex flex-col bg-muted/50 gap-(--frame-gap) px-(--frame-px) py-(--frame-py) rounded-(--frame-radius) style-vega:[--frame-radius:var(--radius-xl)] style-nova:[--frame-radius:var(--radius-xl)] style-lyra:[--frame-radius:0px] style-maia:[--frame-radius:var(--radius-2xl)] style-mira:[--frame-radius:var(--radius-lg)] style-luma:[--frame-radius:var(--radius-4xl)] style-sera:[--frame-radius:0px] style-rhea:[--frame-radius:min(var(--radius-4xl),24px)] [--frame-gap:--spacing(0.75)] [--frame-px:--spacing(0.75)] [--frame-py:--spacing(0.75)] [--frame-panel-header-gap:0rem] [--frame-panel-footer-gap:--spacing(1)] [--frame-panel-px-adjust:0px] [--frame-panel-py-adjust:0px] [--frame-panel-header-px-adjust:0px] [--frame-panel-header-py-adjust:0px] [--frame-panel-footer-px-adjust:0px] [--frame-panel-footer-py-adjust:0px] [--frame-panel-px:calc(var(--frame-panel-px-base)+var(--frame-panel-px-adjust))] [--frame-panel-py:calc(var(--frame-panel-py-base)+var(--frame-panel-py-adjust))] [--frame-panel-header-px:calc(var(--frame-panel-header-px-base)+var(--frame-panel-header-px-adjust))] [--frame-panel-header-py:calc(var(--frame-panel-header-py-base)+var(--frame-panel-header-py-adjust))] [--frame-panel-footer-px:calc(var(--frame-panel-footer-px-base)+var(--frame-panel-footer-px-adjust))] [--frame-panel-footer-py:calc(var(--frame-panel-footer-py-base)+var(--frame-panel-footer-py-adjust))] style-luma:[--frame-gap:--spacing(1)] style-luma:[--frame-px:--spacing(1)] style-luma:[--frame-py:--spacing(1.25)] style-luma:[--frame-panel-header-gap:--spacing(1.5)] style-luma:[--frame-panel-footer-gap:--spacing(1.5)] style-luma:[--frame-panel-py-adjust:--spacing(0.5)] style-luma:[--frame-panel-header-py-adjust:--spacing(1)] style-luma:[--frame-panel-footer-py-adjust:--spacing(1)] [--frame-panel-bg:var(--color-card)] [--frame-panel-border-color:var(--color-border)] [--frame-border-color:var(--color-border)] [--frame-panel-radius:calc(var(--frame-radius)-var(--frame-px)-1px)]", variant, spacing, stacked, dense].join(" ")
}

#[component]
pub fn Frame(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] variant: MaybeProp<FrameVariant>,
    #[prop(into, optional)] spacing: MaybeProp<FrameSpacing>,
    #[prop(into, optional)] stacked: MaybeProp<bool>,
    #[prop(into, optional)] dense: MaybeProp<bool>,
    #[prop(default = "frame")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div class=move || cn!(frame_variants(variant.get(), spacing.get(), stacked.get(), dense.get()), class.get().unwrap_or_default()) data-slot=data_slot data-spacing=move || spacing.get().map(|v| v.as_str())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn FramePanel(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] fit: MaybeProp<bool>,
    #[prop(default = "frame-panel")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div class=move || cn!("relative overflow-hidden rounded-(--frame-panel-radius) border border-(--frame-panel-border-color) bg-(--frame-panel-bg) bg-clip-padding shadow-xs", if !(fit.get().unwrap_or(false)) { "grow" } else { "" }, "before:pointer-events-none before:absolute before:inset-0 before:rounded-[calc(var(--frame-panel-radius)-1px)] before:shadow-black/5", "dark:bg-clip-border dark:before:shadow-white/5", "px-(--frame-panel-px) py-(--frame-panel-py)", class.get().unwrap_or_default()) data-slot=data_slot>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn FrameHeader(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "frame-panel-header")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <header class=move || cn!("flex flex-col gap-(--frame-panel-header-gap) px-(--frame-panel-header-px) py-(--frame-panel-header-py)", class.get().unwrap_or_default()) data-slot=data_slot>
    {children.map(|c| c())}
    </header>
        }
}

#[component]
pub fn FrameTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "frame-panel-title")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div class=move || cn!("text-sm font-semibold", class.get().unwrap_or_default()) data-slot=data_slot>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn FrameDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "frame-panel-description")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div class=move || cn!("text-muted-foreground text-sm", class.get().unwrap_or_default()) data-slot=data_slot>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn FrameFooter(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "frame-panel-footer")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <footer class=move || cn!("flex flex-col gap-(--frame-panel-footer-gap) px-(--frame-panel-footer-px) py-(--frame-panel-footer-py)", class.get().unwrap_or_default()) data-slot=data_slot>
    {children.map(|c| c())}
    </footer>
        }
}
