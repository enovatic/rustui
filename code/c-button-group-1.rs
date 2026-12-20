use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CButtonGroup1() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline>"Button"</Button>
            <Button variant=ButtonVariant::Outline>"Another Button"</Button>
        </ButtonGroup>
    }
}
