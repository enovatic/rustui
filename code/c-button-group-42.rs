use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup42() -> impl IntoView {
    let active = RwSignal::new("market".to_string());
    view! {
        <ButtonGroup>
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class(Signal::derive(move || cn!(if active.get() == "market" { "bg-muted" } else { "" }))).on_click(move || active.set("market".to_string()))>
                    <Icon icon=lucide::TRENDING_UP_ICON decorative=false attr:aria-hidden="true" />
                    "Market"
                </TooltipTrigger>
                <TooltipContent class="max-w-52 text-center">
                    "Execute immediately at best available price"
                </TooltipContent>
            </Tooltip>
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class(Signal::derive(move || cn!(if active.get() == "limit" { "bg-muted" } else { "" }))).on_click(move || active.set("limit".to_string()))>
                    <Icon icon=lucide::TARGET_ICON decorative=false attr:aria-hidden="true" />
                    "Limit"
                </TooltipTrigger>
                <TooltipContent class="max-w-52 text-center">
                    "Execute only at your specified price or better"
                </TooltipContent>
            </Tooltip>
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class(Signal::derive(move || cn!(if active.get() == "stop" { "bg-muted" } else { "" }))).on_click(move || active.set("stop".to_string()))>
                    <Icon icon=lucide::SHIELD_ALERT_ICON decorative=false attr:aria-hidden="true" />
                    "Stop"
                </TooltipTrigger>
                <TooltipContent class="max-w-52 text-center">
                    "Trigger a market order at stop level"
                </TooltipContent>
            </Tooltip>
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class(Signal::derive(move || cn!(if active.get() == "stop-limit" { "bg-muted" } else { "" }))).on_click(move || active.set("stop-limit".to_string()))>
                    <Icon icon=lucide::SHIELD_CHECK_ICON decorative=false attr:aria-hidden="true" />
                    "Stop-Limit"
                </TooltipTrigger>
                <TooltipContent class="max-w-52 text-center">
                    "Trigger a limit order at stop level"
                </TooltipContent>
            </Tooltip>
        </ButtonGroup>
    }
}
