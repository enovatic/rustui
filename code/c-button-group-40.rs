use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CButtonGroup40() -> impl IntoView {
    view! {
        <ButtonGroup orientation=ButtonGroupOrientation::Vertical>
            <Button variant=ButtonVariant::Outline class=cn!("bg-muted justify-start")>"Dashboard"</Button>
            <Button variant=ButtonVariant::Outline class="justify-start">"Analytics"</Button>
            <Button variant=ButtonVariant::Outline class="justify-start">"Settings"</Button>
            <Button variant=ButtonVariant::Outline class="justify-start">"Help"</Button>
        </ButtonGroup>
    }
}
