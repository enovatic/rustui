use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup38() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Skip back">
                <Icon icon=lucide::SKIP_BACK_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Play">
                <Icon icon=lucide::PLAY_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Skip forward">
                <Icon icon=lucide::SKIP_FORWARD_ICON decorative=false attr:aria-hidden="true" />
            </Button>
        </ButtonGroup>
    }
}
