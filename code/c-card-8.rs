use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCard8() -> impl IntoView {
    view! {
        <Card class="group/card relative h-96 w-full max-w-xs overflow-hidden border-0 p-0!">
            <img src="https://picsum.photos/1000/800?grayscale&random=62" alt="Background" width="1000" height="800" class="absolute inset-0 size-full object-cover transition-transform duration-500 group-hover/card:scale-110" />
            <div class="absolute inset-x-0 bottom-0 h-1/2 bg-linear-to-t from-black/60 to-transparent transition-opacity duration-500 group-hover/card:from-black/70" />
            <div class="relative flex h-full flex-col justify-end p-6">
                <h3 class="text-xl font-bold text-white">"Image Scale Effect"</h3>
                <p class="mt-2 text-sm text-white/90">
                    "This card features a smooth image scaling effect and background overlay on hover."
                </p>
            </div>
        </Card>
    }
}
