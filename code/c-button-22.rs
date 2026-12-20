use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButton22() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Destructive>
            <Icon icon=lucide::TRASH2_ICON decorative=false attr:aria-hidden="true" />
            "Delete Account"
        </Button>
    }
}
