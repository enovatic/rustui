use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSkeleton4() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <div class="flex flex-col gap-6">
                <div class="flex flex-col gap-2">
                    <Skeleton class="h-4 w-20" />
                    <Skeleton class="h-10 w-full" />
                </div>
                <div class="flex flex-col gap-2">
                    <Skeleton class="h-4 w-24" />
                    <Skeleton class="h-10 w-full" />
                </div>
                <Skeleton class="h-10 w-28" />
            </div>
        </div>
    }
}
