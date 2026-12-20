use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup37() -> impl IntoView {
    let zoom = RwSignal::new(100);
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Zoom out" on:click=move |_| zoom.set((zoom.get() - 10).max(10))>
                <Icon icon=lucide::MINUS_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <ButtonGroupText class="w-16 justify-center">
                {move || zoom.get().to_string()}
                "%"
            </ButtonGroupText>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Zoom in" on:click=move |_| zoom.set((zoom.get() + 10).min(200))>
                <Icon icon=lucide::PLUS_ICON decorative=false attr:aria-hidden="true" />
            </Button>
        </ButtonGroup>
    }
}
