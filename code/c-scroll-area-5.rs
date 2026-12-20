use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CScrollArea5() -> impl IntoView {
    view! {
        <ScrollArea class="rounded-2xl h-72 w-56 border data-has-overflow-x:py-2.5 data-has-overflow-y:px-2.5">
            <div class="flex w-full flex-col items-center gap-4 py-2">
                <div class="rounded-2xl relative h-36 w-full shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=1" alt="Image 1" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-full shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=2" alt="Image 2" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-full shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=3" alt="Image 3" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-full shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=4" alt="Image 4" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-full shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=5" alt="Image 5" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-full shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=6" alt="Image 6" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-full shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=7" alt="Image 7" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-full shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=8" alt="Image 8" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-full shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=9" alt="Image 9" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-full shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=10" alt="Image 10" class="h-full w-full object-cover" />
                </div>
            </div>
        </ScrollArea>
    }
}
