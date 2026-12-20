use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSkeleton3() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <div class="flex flex-col gap-2">
                <Skeleton class="h-4 w-full" />
                <Skeleton class="h-4 w-full" />
                <Skeleton class="h-4 w-3/4" />
                <div class="mt-4 flex flex-col gap-2">
                    <Skeleton class="h-4 w-full" />
                    <Skeleton class="h-4 w-5/6" />
                </div>
            </div>
        </div>
    }
}
