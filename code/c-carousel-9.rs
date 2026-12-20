use leptos::prelude::*;
use rustui::*;

const ITEMS_COUNT: usize = 10;

#[component]
pub fn CCarousel9() -> impl IntoView {
    let (main, thumbs) = (CarouselApi::new(), CarouselApi::new());
    // Les miniatures suivent l'image choisie.
    Effect::new(move |_| thumbs.scroll_to(main.selected_scroll_snap()));

    let slides = (0..ITEMS_COUNT).map(|index| {
        view! {
            <CarouselItem>
                <div class="bg-muted relative aspect-video overflow-hidden rounded-xl">
                    <img
                        src=format!("https://picsum.photos/1000/800?grayscale&random={}", index + 20)
                        alt=format!("Slide {}", index + 1)
                        width="1000"
                        height="800"
                        class="h-full w-full object-cover"
                    />
                </div>
            </CarouselItem>
        }
    });
    let miniatures = (0..ITEMS_COUNT).map(move |index| {
        let class = move || {
            cn!(
                "relative aspect-square overflow-hidden rounded-lg border-2 transition-all",
                if index == main.selected_scroll_snap() {
                    "border-primary opacity-100"
                } else {
                    "border-transparent opacity-40 hover:opacity-70"
                }
            )
        };
        view! {
            <CarouselItem class="basis-1/5 cursor-pointer pl-2 sm:basis-1/6" on:click=move |_| main.scroll_to(index)>
                <div class=class>
                    <img
                        src=format!("https://picsum.photos/400/400?grayscale&random={}", index + 20)
                        alt=format!("Thumb {}", index + 1)
                        width="400"
                        height="400"
                        class="h-full w-full object-cover"
                    />
                </div>
            </CarouselItem>
        }
    });
    let free = CarouselOptions { contain_scroll: CarouselContain::KeepSnaps, drag_free: true, ..Default::default() };
    view! {
        <div class="flex w-full max-w-md flex-col gap-3 p-4">
            <Carousel api=main class="w-full">
                <CarouselContent>{slides.collect_view()}</CarouselContent>
            </Carousel>
            <Carousel api=thumbs opts=free class="w-full">
                <CarouselContent class="-ml-2 flex-row">{miniatures.collect_view()}</CarouselContent>
            </Carousel>
        </div>
    }
}
