use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCarousel5() -> impl IntoView {
    let autoplay = CarouselAutoplay::new(CarouselAutoplayOptions { delay: 2000.0.into(), ..Default::default() });
    let slides = (0..5).map(|index| {
        view! {
            <CarouselItem>
                <div class="p-1">
                    <Card class="relative aspect-square overflow-hidden border-0 p-0">
                        <img
                            src=format!("https://picsum.photos/800/800?grayscale&random={}", index + 25)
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
        <Carousel plugins=autoplay class="w-full max-w-xs">
            <CarouselContent>{slides.collect_view()}</CarouselContent>
            <CarouselPrevious />
            <CarouselNext />
        </Carousel>
    }
}
