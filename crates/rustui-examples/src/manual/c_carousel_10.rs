use leptos::prelude::*;
use rustui::*;

const ITEMS_COUNT: usize = 10;

#[component]
pub fn CCarousel10() -> impl IntoView {
    let (main, thumbs) = (CarouselApi::new(), CarouselApi::new());
    // Les miniatures suivent l'image choisie.
    Effect::new(move |_| thumbs.scroll_to(main.selected_scroll_snap()));

    let slides = (0..ITEMS_COUNT).map(|index| {
        view! {
            <CarouselItem>
                <div class="bg-muted relative aspect-video w-full overflow-hidden">
                    <img
                        src=format!("https://picsum.photos/1200/675?grayscale&random={}", index + 60)
                        alt=format!("Slide {}", index + 1)
                        width="1200"
                        height="675"
                        class="h-full w-full object-cover"
                    />
                </div>
            </CarouselItem>
        }
    });
    let miniatures = (0..ITEMS_COUNT).map(move |index| {
        let class = move || {
            cn!(
                "relative aspect-square overflow-hidden rounded-md border-2 transition-all duration-300",
                if index == main.selected_scroll_snap() {
                    "border-white opacity-100 ring-2 ring-black/20"
                } else {
                    "border-white/40 opacity-50 hover:opacity-80"
                }
            )
        };
        view! {
            <CarouselItem class="basis-1/4 cursor-pointer pl-2 sm:basis-1/8" on:click=move |_| main.scroll_to(index)>
                <div class=class>
                    <img
                        src=format!("https://picsum.photos/200/200?grayscale&random={}", index + 60)
                        alt=format!("Thumb {}", index + 1)
                        width="200"
                        height="200"
                        class="h-full w-full object-cover"
                    />
                </div>
            </CarouselItem>
        }
    });
    let free = CarouselOptions { contain_scroll: CarouselContain::KeepSnaps, drag_free: true, ..Default::default() };
    view! {
        <div class="flex w-full max-w-2xl items-center justify-center p-4">
            <div class="group relative w-full overflow-hidden rounded-xl">
                <Carousel api=main class="w-full">
                    <CarouselContent>{slides.collect_view()}</CarouselContent>
                </Carousel>
                <div class="absolute inset-x-0 bottom-0 bg-linear-to-t from-black/60 to-transparent p-4 transition-opacity duration-300">
                    <div class="relative mx-auto w-full max-w-md">
                        <Carousel api=thumbs opts=free class="w-full">
                            <CarouselContent class="-ml-2 flex-row">{miniatures.collect_view()}</CarouselContent>
                        </Carousel>
                    </div>
                </div>
            </div>
        </div>
    }
}
