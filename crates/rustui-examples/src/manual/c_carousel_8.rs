use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCarousel8() -> impl IntoView {
    let slides = (0..5).map(|index| {
        view! {
            <CarouselItem>
                <div class="p-1">
                    <Card class="group/card relative aspect-video overflow-hidden border-0 p-0">
                        <img
                            src=format!("https://picsum.photos/1000/800?grayscale&random={}", index + 10)
                            alt=format!("Slide {}", index + 1)
                            width="1000"
                            height="800"
                            class="absolute inset-0 size-full scale-100 object-cover transition-transform duration-500 ease-in-out group-hover/card:scale-105"
                        />
                        <div class="absolute inset-x-0 bottom-0 h-1/2 bg-linear-to-t from-black/80 to-transparent"></div>
                        <div class="relative flex h-full flex-col justify-end p-6">
                            <h3 class="text-xl font-bold text-white">"Slide " {index + 1}</h3>
                            <p class="text-sm text-white/90">
                                "Beautiful landscape description for slide " {index + 1} "."
                            </p>
                        </div>
                    </Card>
                </div>
            </CarouselItem>
        }
    });
    view! {
        <Carousel class="w-full max-w-md">
            <CarouselContent>{slides.collect_view()}</CarouselContent>
            <CarouselPrevious />
            <CarouselNext />
        </Carousel>
    }
}
