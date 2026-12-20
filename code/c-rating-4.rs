use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CRating4() -> impl IntoView {
    let product_rating = RwSignal::new(0);
    view! {
        <div class="space-y-8">
            <Rating rating=Signal::derive(move || f64::from(product_rating.get())) editable=true on_rating_change=move |next| {
                    product_rating.set(next);
                    toast::success("Rated {rating} out of 5").description(format!("Rated {} out of 5", next)).show();
                } show_value=true />
        </div>
    }
}
