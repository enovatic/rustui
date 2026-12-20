use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CButton13() -> impl IntoView {
    view! {
        <Button disabled=true>
            <Spinner attr:aria-hidden="true" />
            "Please wait"
        </Button>
    }
}
