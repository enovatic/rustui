use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCarousel2() -> impl IntoView {
    let opts = CarouselOptions { align: CarouselAlign::Start, ..Default::default() };
    let slides = (0..5).map(|index| {
        view! {
            <CarouselItem class="basis-1/2 pt-1">
                <div class="p-1">
                    <Card class="relative h-[145px] overflow-hidden border-0 p-0">
                        <img
                            src=format!("https://picsum.photos/600/300?grayscale&random={}", index + 10)
                            alt=format!("Slide {}", index + 1)
                            width="600"
                            height="300"
                            class="h-full w-full object-cover"
                        />
                    </Card>
                </div>
            </CarouselItem>
        }
    });
    view! {
        <div class="flex w-full items-center justify-center p-6">
            <Carousel opts orientation=Orientation::Vertical class="w-full max-w-xs">
                <CarouselContent class="-mt-1 h-[325px]">{slides.collect_view()}</CarouselContent>
                <CarouselPrevious />
                <CarouselNext />
            </Carousel>
        </div>
    }
}
