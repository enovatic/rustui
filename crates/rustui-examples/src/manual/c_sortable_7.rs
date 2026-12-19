use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[derive(Clone, Copy)]
struct Picture {
    id: &'static str,
    name: &'static str,
    dimensions: &'static str,
    size: &'static str,
}

const PICTURES: [Picture; 6] = [
    Picture { id: "1", name: "hero-banner.jpg", dimensions: "1920×1080", size: "2.4 MB" },
    Picture { id: "2", name: "product-shot.png", dimensions: "800×600", size: "1.8 MB" },
    Picture { id: "3", name: "team-photo.jpg", dimensions: "1200×800", size: "3.2 MB" },
    Picture { id: "4", name: "logo-dark.svg", dimensions: "240×60", size: "12 KB" },
    Picture { id: "5", name: "og-image.png", dimensions: "1200×630", size: "890 KB" },
    Picture { id: "6", name: "favicon.ico", dimensions: "32×32", size: "4 KB" },
];

#[component]
pub fn CSortable7() -> impl IntoView {
    let pictures = RwSignal::new(PICTURES.to_vec());
    view! {
        <div class="mx-auto w-full max-w-md">
            <Frame spacing=FrameSpacing::Xs>
                <FrameHeader>
                    <FrameTitle>"Media Library"</FrameTitle>
                    <FrameDescription>"Drag to reorder display priority"</FrameDescription>
                </FrameHeader>
                <FramePanel class="p-2!">
                    <Sortable
                        value=pictures
                        on_value_change=move |next| pictures.set(next)
                        get_item_value=|picture: &Picture| picture.id.to_string()
                        strategy=SortableStrategy::Grid
                        class="grid grid-cols-3 gap-2"
                    >
                        <For each=move || pictures.get() key=|picture| picture.id let:picture>
                            <SortableItem value=picture.id>
                                <div class="bg-muted group rounded-lg relative flex flex-col items-center justify-center gap-2 border p-4">
                                    <SortableItemHandle class="text-muted-foreground hover:text-foreground absolute top-1.5 right-1.5 opacity-0 transition-opacity group-hover:opacity-100">
                                        <Icon icon=lucide::GRIP_VERTICAL_ICON class="size-3.5" />
                                    </SortableItemHandle>
                                    <Icon icon=lucide::IMAGE_ICON class="text-muted-foreground size-5" />
                                    <div class="w-full text-center">
                                        <p class="truncate text-xs font-medium">{picture.name}</p>
                                        <p class="text-muted-foreground text-[10px]">
                                            {picture.dimensions} " · " {picture.size}
                                        </p>
                                    </div>
                                </div>
                            </SortableItem>
                        </For>
                    </Sortable>
                </FramePanel>
            </Frame>
        </div>
    }
}
