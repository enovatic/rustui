use leptos::prelude::*;
use rustui::icons::{IconData, lucide};
use rustui::*;

#[derive(Clone, Copy)]
enum Kind {
    Image,
    Document,
    Audio,
    Video,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Self::Image => "image",
            Self::Document => "document",
            Self::Audio => "audio",
            Self::Video => "video",
        }
    }

    fn icon(self) -> IconData {
        match self {
            Self::Image => lucide::IMAGE_ICON,
            Self::Document => lucide::FILE_TEXT_ICON,
            Self::Audio => lucide::MUSIC_ICON,
            Self::Video => lucide::VIDEO_ICON,
        }
    }

    fn color(self) -> BadgeVariant {
        match self {
            Self::Image => BadgeVariant::PrimaryLight,
            Self::Document => BadgeVariant::SuccessLight,
            Self::Audio => BadgeVariant::DestructiveLight,
            Self::Video => BadgeVariant::InfoLight,
        }
    }
}

#[derive(Clone, Copy)]
struct Media {
    id: &'static str,
    title: &'static str,
    description: &'static str,
    kind: Kind,
    size: &'static str,
}

const MEDIA: [Media; 5] = [
    Media { id: "1", title: "Product Demo", description: "Main product image", kind: Kind::Image, size: "2.4 MB" },
    Media {
        id: "2",
        title: "Product Specification",
        description: "Technical details document",
        kind: Kind::Document,
        size: "1.2 MB",
    },
    Media {
        id: "3",
        title: "Product Demo Video",
        description: "How to use the product",
        kind: Kind::Video,
        size: "15.7 MB",
    },
    Media {
        id: "4",
        title: "Product Audio Guide",
        description: "Audio instructions",
        kind: Kind::Audio,
        size: "8.3 MB",
    },
    Media {
        id: "5",
        title: "Product Specification",
        description: "Additional product view",
        kind: Kind::Image,
        size: "3.1 MB",
    },
];

#[component]
pub fn CSortable1() -> impl IntoView {
    let items = RwSignal::new(MEDIA.to_vec());
    let reorder = move |next: Vec<Media>| {
        let order: Vec<_> = next.iter().enumerate().map(|(at, item)| format!("{}. {}", at + 1, item.title)).collect();
        items.set(next);
        toast::success("Items reordered successfully!").description(order.join(", ")).show();
    };
    view! {
        <div class="mx-auto w-full max-w-xl space-y-8 p-6">
            <Sortable
                value=items
                on_value_change=reorder
                get_item_value=|item: &Media| item.id.to_string()
                class="space-y-2"
            >
                <For each=move || items.get() key=|item| item.id let:item>
                    <SortableItem value=item.id>
                        <div class="bg-background border-border hover:bg-accent/50 rounded-md flex cursor-pointer items-center gap-3 border p-3 transition-colors">
                            <SortableItemHandle class="text-muted-foreground hover:text-foreground">
                                <Icon icon=lucide::GRIP_VERTICAL_ICON class="h-4 w-4" />
                            </SortableItemHandle>

                            <div class="text-muted-foreground flex items-center gap-2">
                                <Icon icon=item.kind.icon() class="h-4 w-4" />
                            </div>

                            <div class="min-w-0 flex-1">
                                <h4 class="truncate text-sm font-medium">{item.title}</h4>
                                <p class="text-muted-foreground truncate text-xs">{item.description}</p>
                            </div>

                            <div class="flex items-center gap-2">
                                <Badge variant=item.kind.color()>{item.kind.name()}</Badge>
                                <span class="text-muted-foreground text-xs">{item.size}</span>
                            </div>
                        </div>
                    </SortableItem>
                </For>
            </Sortable>
        </div>
    }
}
