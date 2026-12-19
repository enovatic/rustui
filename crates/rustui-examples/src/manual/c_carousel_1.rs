use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCarousel1() -> impl IntoView {
    let slides = (0..5).map(|index| {
        view! {
            <CarouselItem>
                <div class="p-1">
                    <Card class="relative aspect-square overflow-hidden border-0 p-0">
                        <img
                            src=format!("https://picsum.photos/800/800?grayscale&random={}", index + 1)
                            alt=format!("Slide {}", index + 1)
                            width="800"
                            height="800"
                            class="h-full w-full object-cover"
                        />
                    </Card>
                </div>
            </CarouselItem>
        }
    });
    view! {
        <Carousel class="w-full max-w-xs">
            <CarouselContent>{slides.collect_view()}</CarouselContent>
            <CarouselPrevious class="hidden sm:inline-flex" />
            <CarouselNext class="hidden sm:inline-flex" />
        </Carousel>
    }
}
