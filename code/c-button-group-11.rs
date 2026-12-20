use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup11() -> impl IntoView {
    view! {
        <ButtonGroup>
            <ButtonGroup>
                <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm>
                    <Icon icon=lucide::ARROW_LEFT_ICON decorative=false attr:aria-hidden="true" />
                </Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"1"</Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"2"</Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"3"</Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm>
                    <Icon icon=lucide::ARROW_RIGHT_ICON decorative=false attr:aria-hidden="true" />
                </Button>
            </ButtonGroup>
        </ButtonGroup>
    }
}
