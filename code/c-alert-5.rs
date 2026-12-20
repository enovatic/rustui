use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAlert5() -> impl IntoView {
    view! {
        <Alert variant=AlertVariant::Info>
            <Icon icon=lucide::CIRCLE_ALERT_ICON />
            <AlertTitle>"Info! Something important"</AlertTitle>
            <AlertDescription>"This is an important message. Please read it carefully."</AlertDescription>
        </Alert>
    }
}
