use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CRating7() -> impl IntoView {
    let rating = RwSignal::new(3.5);
    view! {
        <div class="mx-auto flex w-full max-w-xs flex-col items-center gap-4">
            <Rating rating=rating on_rating_change=move |stars| rating.set(f64::from(stars)) editable=true />
            <p class="text-muted-foreground text-sm">
                "Your rating:"
                {" "}
                <span class="text-foreground font-semibold">{move || format!("{:.1}", rating.get())}</span>
                {" "}
                "/ 5"
            </p>
        </div>
    }
}
