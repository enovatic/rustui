use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup35() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>
                <Icon icon=lucide::CHEVRON_LEFT_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>"1"</Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>"2"</Button>
            <Button variant=ButtonVariant::Default size=ButtonSize::Icon class="border-primary border">
                "3"
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>"4"</Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>"5"</Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>
                <Icon icon=lucide::CHEVRON_RIGHT_ICON decorative=false attr:aria-hidden="true" />
            </Button>
        </ButtonGroup>
    }
}
