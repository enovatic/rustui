use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CAspectRatio7() -> impl IntoView {
    view! {
        <div class="w-full max-w-xs">
            <AspectRatio ratio=0.8 class="bg-muted rounded-xl overflow-hidden border">
                <img src="https://picsum.photos/1000/800?grayscale&random=7" alt="4:5" width="1000" height="800" class="h-full w-full object-cover" />
            </AspectRatio>
        </div>
    }
}
