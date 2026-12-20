use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSkeleton1() -> impl IntoView {
    view! {
        <div class="flex items-center gap-4">
            <Skeleton class="h-12 w-12 rounded-full" />
            <div class="space-y-2">
                <Skeleton class="h-4 w-[200px]" />
                <Skeleton class="h-4 w-[140px]" />
            </div>
        </div>
    }
}
