use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCarousel6() -> impl IntoView {
    let opts = CarouselOptions { align: CarouselAlign::Center, r#loop: true, ..Default::default() };
    let slides = (0..5).map(|index| {
        view! {
            <CarouselItem class="basis-[70%]">
                <div class="p-1">
                    <Card class="relative aspect-video overflow-hidden border-0 p-0">
                        <img
                            src=format!("https://picsum.photos/800/450?grayscale&random={}", index + 30)
                            alt=format!("Slide {}", index + 1)
                            width="800"
                            height="450"
                            class="h-full w-full object-cover"
                        />
                    </Card>
                </div>
            </CarouselItem>
        }
    });
    view! {
        <Carousel opts class="w-full max-w-xs">
            <CarouselContent>{slides.collect_view()}</CarouselContent>
            <CarouselPrevious />
            <CarouselNext />
        </Carousel>
    }
}
