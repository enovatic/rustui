use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup45() -> impl IntoView {
    let active = RwSignal::new("development".to_string());
    view! {
        <ButtonGroup>
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class(Signal::derive(move || cn!(if active.get() == "development" { "bg-muted" } else { "" }))).on_click(move || active.set("development".to_string()))>
                    <Icon icon=lucide::CODE2_ICON decorative=false attr:aria-hidden="true" />
                    "Dev"
                </TooltipTrigger>
                <TooltipContent>"Local development environment"</TooltipContent>
            </Tooltip>
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class(Signal::derive(move || cn!(if active.get() == "staging" { "bg-muted" } else { "" }))).on_click(move || active.set("staging".to_string()))>
                    <Icon icon=lucide::TEST_TUBE2_ICON decorative=false attr:aria-hidden="true" />
                    "Staging"
                </TooltipTrigger>
                <TooltipContent>"Pre-production mirror"</TooltipContent>
            </Tooltip>
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class(Signal::derive(move || cn!(if active.get() == "production" { "bg-muted" } else { "" }))).on_click(move || active.set("production".to_string()))>
                    <Icon icon=lucide::GLOBE_ICON decorative=false attr:aria-hidden="true" />
                    "Production"
                </TooltipTrigger>
                <TooltipContent>"Live environment — affects real users"</TooltipContent>
            </Tooltip>
            {move || (active.get() == "production").then(|| view! {
                    <ButtonGroupText class="bg-transparent">
                        <div class="bg-success size-1.5 rounded-full" />
                        <span>"Live"</span>
                    </ButtonGroupText>
            })}
        </ButtonGroup>
    }
}
