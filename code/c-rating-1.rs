use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CRating1() -> impl IntoView {
    view! {
        <Rating rating=4.0 />
    }
}
