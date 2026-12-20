use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAlert6() -> impl IntoView {
    view! {
        <Alert variant=AlertVariant::Success>
            <Icon icon=lucide::CIRCLE_CHECK_ICON />
            <AlertTitle>"Success! All good"</AlertTitle>
            <AlertDescription>
                "Everything is working as expected. You can continue with your task."
            </AlertDescription>
        </Alert>
    }
}
