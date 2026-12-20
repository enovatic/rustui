use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButton26() -> impl IntoView {
    view! {
        <Button size=ButtonSize::IconLg attr:aria-label="Play">
            <Icon icon=lucide::PLAY_ICON decorative=false attr:aria-hidden="true" />
        </Button>
    }
}
