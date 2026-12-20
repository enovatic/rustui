use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CAlert1() -> impl IntoView {
    view! {
        <Alert>
            <AlertTitle>"Alert!"</AlertTitle>
            <AlertDescription>"This is an alert with a title and description."</AlertDescription>
        </Alert>
    }
}
