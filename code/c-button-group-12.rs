use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup12() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm attr:aria-label="Align left">
                <Icon icon=lucide::ALIGN_LEFT_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm attr:aria-label="Align center">
                <Icon icon=lucide::ALIGN_CENTER_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm attr:aria-label="Align right">
                <Icon icon=lucide::ALIGN_RIGHT_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm attr:aria-label="Align justify">
                <Icon icon=lucide::MENU_ICON decorative=false attr:aria-hidden="true" />
            </Button>
        </ButtonGroup>
    }
}
