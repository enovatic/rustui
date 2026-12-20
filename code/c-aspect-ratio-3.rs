use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CAspectRatio3() -> impl IntoView {
    view! {
        <div class="w-full max-w-xs">
            <AspectRatio ratio=1.0 class="bg-muted rounded-xl overflow-hidden border">
                <img src="https://picsum.photos/1000/800?grayscale&random=3" alt="1:1" width="1000" height="800" class="h-full w-full object-cover" />
            </AspectRatio>
        </div>
    }
}
