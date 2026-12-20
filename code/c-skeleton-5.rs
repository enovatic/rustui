use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSkeleton5() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-lg flex-col gap-4">
            <div class="flex gap-4 border-b pb-2">
                <Skeleton class="h-4 flex-1" />
                <Skeleton class="h-4 w-24" />
                <Skeleton class="h-4 w-20" />
            </div>
            <div class="flex gap-4">
                <Skeleton class="h-4 flex-1" />
                <Skeleton class="h-4 w-24" />
                <Skeleton class="h-4 w-20" />
            </div>
            <div class="flex gap-4">
                <Skeleton class="h-4 flex-1" />
                <Skeleton class="h-4 w-24" />
                <Skeleton class="h-4 w-20" />
            </div>
            <div class="flex gap-4">
                <Skeleton class="h-4 flex-1" />
                <Skeleton class="h-4 w-24" />
                <Skeleton class="h-4 w-20" />
            </div>
            <div class="flex gap-4">
                <Skeleton class="h-4 flex-1" />
                <Skeleton class="h-4 w-24" />
                <Skeleton class="h-4 w-20" />
            </div>
        </div>
    }
}
