use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAlert8() -> impl IntoView {
    view! {
        <Alert variant=AlertVariant::Destructive>
            <Icon icon=lucide::CIRCLE_ALERT_ICON />
            <AlertTitle>"Error! Something went wrong"</AlertTitle>
            <AlertDescription>"Please try again. If the problem persists, contact support."</AlertDescription>
        </Alert>
    }
}
