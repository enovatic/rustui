use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup8() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline>
                <Icon icon=lucide::HEART_ICON decorative=false attr:aria-hidden="true" />
                "Like"
            </Button>
            <Button variant=ButtonVariant::Outline class="w-12" render=As::span()>"1.2K"</Button>
        </ButtonGroup>
    }
}
