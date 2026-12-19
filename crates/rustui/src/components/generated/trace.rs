// @generated par tools/codegen/port.mjs depuis registry/bases/base/ui/trace.tsx (MIT, Keenthemes Inc / shadcn). Ne pas modifier.
use crate::cn;
use leptos::prelude::*;

/// Valeurs de `TraceLineStatus`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TraceLineStatus {
    Running,
    Error,
    Pending,
}

impl TraceLineStatus {
    pub const ALL: &'static [Self] = &[Self::Running, Self::Error, Self::Pending];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Error => "error",
            Self::Pending => "pending",
        }
    }
}

#[component]
pub fn Trace(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "trace")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <div data-slot=data_slot class=move || cn!("cn-trace flex w-full min-w-0 flex-col *:has-[>[data-slot=trace-line]]:flex *:has-[>[data-slot=trace-line]]:w-fit *:has-[>[data-slot=trace-line]]:max-w-full *:has-[>[data-slot=trace-line]]:min-w-0 *:has-[>[data-slot=trace-line]]:text-left *:has-[>[data-slot=trace-line]]:outline-none", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </div>
        }
}

#[component]
pub fn TraceLine(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] status: MaybeProp<TraceLineStatus>,
    #[prop(default = "trace-line")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <span data-slot=data_slot data-status=move || status.get().map(|v| v.as_str()) class=move || cn!("cn-trace-line flex w-fit max-w-full min-w-0 items-center text-muted-foreground transition-colors in-[a,button]:cursor-pointer in-[a:hover,button:hover]:text-foreground data-[status=error]:text-destructive data-[status=error]:in-[a:hover,button:hover]:text-destructive data-[status=pending]:opacity-60 data-[status=running]:*:data-[slot=trace-title]:shimmer", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </span>
        }
}

#[component]
pub fn TraceIcon(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "trace-icon")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <span data-slot=data_slot aria-hidden="true" class=move || cn!("cn-trace-icon flex shrink-0 items-center justify-center [&_svg]:pointer-events-none", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </span>
        }
}

#[component]
pub fn TraceTitle(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "trace-title")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <span data-slot=data_slot class=move || cn!("cn-trace-title min-w-0 truncate motion-reduce:shimmer-none", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </span>
        }
}

#[component]
pub fn TraceDescription(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(default = "trace-description")] data_slot: &'static str,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
    <span data-slot=data_slot class=move || cn!("cn-trace-description shrink-0 text-muted-foreground/70 tabular-nums", class.get().unwrap_or_default())>
    {children.map(|c| c())}
    </span>
        }
}
