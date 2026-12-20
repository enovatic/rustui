use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCarousel4() -> impl IntoView {
    let opts = CarouselOptions { align: CarouselAlign::Start, ..Default::default() };
    let slides = (0..8).map(|index| {
        view! {
            <CarouselItem class="sm:basis-1/2 md:basis-1/3 lg:basis-1/4">
                <div class="p-1">
                    <Card class="relative aspect-3/4 overflow-hidden border-0 p-0">
                        <img
                            src=format!("https://picsum.photos/600/800?grayscale&random={}", index + 15)
                            alt=format!("Slide {}", index + 1)
                            width="600"
                            height="800"
                            class="h-full w-full object-cover"
                        />
                    </Card>
                </div>
            </CarouselItem>
        }
    });
    view! {
        <Carousel opts class="w-full max-w-3xl">
            <CarouselContent>{slides.collect_view()}</CarouselContent>
            <CarouselPrevious class="hidden sm:inline-flex" />
            <CarouselNext class="hidden sm:inline-flex" />
        </Carousel>
    }
}
