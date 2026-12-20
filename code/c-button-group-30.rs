use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup30() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Default attr:aria-label="Following 2.4k" class="border-primary">
                <Icon icon=lucide::STAR_ICON />
                "Star"
            </Button>
            <ButtonGroupText class="border-primary">"2.4k"</ButtonGroupText>
        </ButtonGroup>
    }
}
