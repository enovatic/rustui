use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCarousel11() -> impl IntoView {
    let api = CarouselApi::new();
    let count = Memo::new(move |_| api.scroll_snap_list().len());
    let slides = (0..5).map(|index| {
        view! {
            <CarouselItem>
                <div class="p-1">
                    <Card class="group/card relative aspect-square overflow-hidden border-0 p-0">
                        <img
                            src=format!("https://picsum.photos/800/800?grayscale&random={}", index + 45)
                            alt=format!("Slide {}", index + 1)
                            width="800"
                            height="800"
                            class="absolute inset-0 size-full scale-100 object-cover transition-transform duration-500 ease-in-out group-hover/card:scale-105"
                        />
                        <div class="absolute inset-x-0 bottom-0 h-1/2 bg-linear-to-t from-black/80 to-transparent"></div>
                        <div class="absolute inset-0 top-auto flex flex-col justify-end bg-black/20 p-4">
                            <h3 class="text-xl font-bold text-white">"Slide " {index + 1}</h3>
                            <p class="text-sm text-white/90">
                                "Feature description for slide " {index + 1} "."
                            </p>
                        </div>
                    </Card>
                </div>
            </CarouselItem>
        }
    });
    let dot = move |index: usize| {
        let class = move || {
            cn!(
                "h-2 cursor-pointer rounded-full transition-all duration-500 ease-in-out",
                if index == api.selected_scroll_snap() {
                    "bg-primary w-4 opacity-100"
                } else {
                    "bg-muted-foreground w-2 opacity-30 hover:opacity-50"
                }
            )
        };
        view! {
            <button
                class=class
                on:click=move |_| api.scroll_to(index)
                aria-label=format!("Go to slide {}", index + 1)
            ></button>
        }
    };
    view! {
        <Carousel api class="w-full max-w-xs">
            <CarouselContent>{slides.collect_view()}</CarouselContent>
            <div class="flex justify-center gap-2 py-3">{move || (0..count.get()).map(dot).collect_view()}</div>
        </Carousel>
    }
}
