use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAlert2() -> impl IntoView {
    view! {
        <Alert>
            <Icon icon=lucide::CIRCLE_CHECK_ICON />
            <AlertTitle>"Alert!"</AlertTitle>
            <AlertDescription>"This is an alert with icon, title and description."</AlertDescription>
        </Alert>
    }
}
