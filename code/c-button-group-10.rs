use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup10() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>
                <Icon icon=lucide::ARROW_LEFT_ICON decorative=false attr:aria-hidden="true" />
                "Previous"
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"1"</Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"2"</Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"3"</Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>
                "Next"
                <Icon icon=lucide::ARROW_RIGHT_ICON decorative=false attr:aria-hidden="true" />
            </Button>
        </ButtonGroup>
    }
}
