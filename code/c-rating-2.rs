use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CRating2() -> impl IntoView {
    view! {
        <Rating rating=3.5 />
    }
}
