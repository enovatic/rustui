use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CAspectRatio8() -> impl IntoView {
    view! {
        <div class="w-full max-w-md">
            <AspectRatio ratio=1.6 class="bg-muted rounded-xl overflow-hidden border">
                <img src="https://picsum.photos/1000/800?grayscale&random=8" alt="16:10" width="1000" height="800" class="h-full w-full object-cover" />
            </AspectRatio>
        </div>
    }
}
