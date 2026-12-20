use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButton25() -> impl IntoView {
    view! {
        <Button size=ButtonSize::IconSm variant=ButtonVariant::Ghost attr:aria-label="Notifications">
            <Icon icon=lucide::BELL_ICON decorative=false attr:aria-hidden="true" />
        </Button>
    }
}
