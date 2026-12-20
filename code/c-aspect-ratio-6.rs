use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CAspectRatio6() -> impl IntoView {
    view! {
        <div class="w-full max-w-md">
            <AspectRatio ratio=1.5 class="bg-muted rounded-xl overflow-hidden border">
                <img src="https://picsum.photos/1000/800?grayscale&random=6" alt="3:2" width="1000" height="800" class="h-full w-full object-cover" />
            </AspectRatio>
        </div>
    }
}
