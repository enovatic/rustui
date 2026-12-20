use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup29() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline>
                <Icon icon=lucide::USER_PLUS_ICON decorative=false attr:aria-hidden="true" />
                "Follow"
            </Button>
            <ButtonGroupText class="text-muted-foreground">"2.4k followers"</ButtonGroupText>
        </ButtonGroup>
    }
}
