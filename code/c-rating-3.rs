use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CRating3() -> impl IntoView {
    view! {
        <Rating rating=4.5 show_value=true />
    }
}
