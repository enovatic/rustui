use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAlert7() -> impl IntoView {
    view! {
        <Alert variant=AlertVariant::Warning>
            <Icon icon=lucide::ALERT_TRIANGLE_ICON />
            <AlertTitle>"Warning! Something is wrong"</AlertTitle>
            <AlertDescription>
                "Please check your settings. If the problem persists, contact support."
            </AlertDescription>
        </Alert>
    }
}
