use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CButtonGroup2() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline>"Button"</Button>
            <Input attr:placeholder="Type something here..." />
        </ButtonGroup>
    }
}
