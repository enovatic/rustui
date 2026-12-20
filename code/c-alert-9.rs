use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAlert9() -> impl IntoView {
    view! {
        <Alert variant=AlertVariant::Invert>
            <Icon icon=lucide::CIRCLE_ALERT_ICON class="text-success" />
            <AlertTitle>"Notification! All good"</AlertTitle>
            <AlertDescription>"This is a notification alert with a title and description."</AlertDescription>
        </Alert>
    }
}
