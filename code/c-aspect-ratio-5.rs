use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CAspectRatio5() -> impl IntoView {
    view! {
        <div class="w-full max-w-xs">
            <AspectRatio ratio=0.5625 class="bg-muted rounded-xl overflow-hidden border">
                <img src="https://picsum.photos/1000/800?grayscale&random=5" alt="9:16" width="1000" height="800" class="h-full w-full object-cover" />
            </AspectRatio>
        </div>
    }
}
