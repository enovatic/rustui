use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CScrollArea2() -> impl IntoView {
    view! {
        <ScrollArea class="rounded-2xl h-auto max-w-96 border">
            <div class="flex w-max gap-4 p-4">
                <div class="rounded-2xl relative h-36 w-40 shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=1" alt="Image 1" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-40 shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=2" alt="Image 2" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-40 shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=3" alt="Image 3" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-40 shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=4" alt="Image 4" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-40 shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=5" alt="Image 5" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-40 shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=6" alt="Image 6" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-40 shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=7" alt="Image 7" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-40 shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=8" alt="Image 8" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-40 shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=9" alt="Image 9" class="h-full w-full object-cover" />
                </div>
                <div class="rounded-2xl relative h-36 w-40 shrink-0 overflow-hidden border">
                    <img src="https://picsum.photos/400/300?random=10" alt="Image 10" class="h-full w-full object-cover" />
                </div>
            </div>
            <ScrollBar orientation=Orientation::Horizontal />
        </ScrollArea>
    }
}
