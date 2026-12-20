use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCarousel3() -> impl IntoView {
    let opts = CarouselOptions { align: CarouselAlign::Start, ..Default::default() };
    let slides = (0..5).map(|index| {
        view! {
            <CarouselItem class="basis-1/3">
                <div class="p-1">
                    <Card class="relative aspect-square overflow-hidden border-0 p-0">
                        <img
                            src=format!("https://picsum.photos/400/400?grayscale&random={}", index + 5)
                            alt=format!("Slide {}", index + 1)
                            width="400"
                            height="400"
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
