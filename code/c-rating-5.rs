use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CRating5() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-4">
            <Rating rating=4.0 size=RatingSize::Sm />
            <Rating rating=4.0 />
            <Rating rating=4.0 size=RatingSize::Lg />
        </div>
    }
}
