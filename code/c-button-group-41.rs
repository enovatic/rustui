use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup41() -> impl IntoView {
    let active = RwSignal::new("claude".to_string());
    view! {
        <ButtonGroup>
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class(Signal::derive(move || cn!(if active.get() == "gpt4o" { "bg-muted" } else { "" }))).on_click(move || active.set("gpt4o".to_string()))>
                    <Icon icon=lucide::ZAP_ICON decorative=false attr:aria-hidden="true" />
                    "GPT-4o"
                    <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Xs>"Fast"</Badge>
                </TooltipTrigger>
                <TooltipContent>"128k context, fastest response"</TooltipContent>
            </Tooltip>
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class(Signal::derive(move || cn!(if active.get() == "claude" { "bg-muted" } else { "" }))).on_click(move || active.set("claude".to_string()))>
                    <Icon icon=lucide::BRAIN_ICON decorative=false attr:aria-hidden="true" />
                    "Claude"
                    <Badge variant=BadgeVariant::InfoLight size=BadgeSize::Xs>"Pro"</Badge>
                </TooltipTrigger>
                <TooltipContent>"200k context, best for analysis"</TooltipContent>
            </Tooltip>
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class(Signal::derive(move || cn!(if active.get() == "gemini" { "bg-muted" } else { "" }))).on_click(move || active.set("gemini".to_string()))>
                    <Icon icon=lucide::FLASK_CONICAL_ICON decorative=false attr:aria-hidden="true" />
                    "Gemini"
                    <Badge variant=BadgeVariant::WarningLight size=BadgeSize::Xs>"Preview"</Badge>
                </TooltipTrigger>
                <TooltipContent>"1M context, experimental"</TooltipContent>
            </Tooltip>
        </ButtonGroup>
    }
}
