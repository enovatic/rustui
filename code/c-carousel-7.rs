use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCarousel7() -> impl IntoView {
    let slides = (0..5).map(|index| {
        view! {
            <CarouselItem class="basis-1/2 pl-1">
                <div class="p-1">
                    <Card class="relative aspect-square overflow-hidden border-0 p-0">
                        <img
                            src=format!("https://picsum.photos/600/600?grayscale&random={}", index + 35)
                            alt=format!("Slide {}", index + 1)
                            width="600"
                            height="600"
                            class="h-full w-full object-cover"
                        />
                    </Card>
                </div>
            </CarouselItem>
        }
    });
    view! {
        <Carousel class="w-full max-w-xs">
            <CarouselContent class="-ml-1">{slides.collect_view()}</CarouselContent>
            <CarouselPrevious />
            <CarouselNext />
        </Carousel>
    }
}
