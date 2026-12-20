use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CAspectRatio4() -> impl IntoView {
    view! {
        <div class="w-full max-w-md">
            <AspectRatio ratio=2.3333333333333335 class="bg-muted rounded-xl overflow-hidden border">
                <img src="https://picsum.photos/1000/800?grayscale&random=4" alt="21:9" width="1000" height="800" class="h-full w-full object-cover" />
            </AspectRatio>
        </div>
    }
}
