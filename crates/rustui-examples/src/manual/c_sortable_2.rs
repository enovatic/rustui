use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Image,
    Document,
    Audio,
    Video,
    Featured,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Self::Image => "image",
            Self::Document => "document",
            Self::Audio => "audio",
            Self::Video => "video",
            Self::Featured => "featured",
        }
    }

    fn color(self) -> BadgeVariant {
        match self {
            Self::Image => BadgeVariant::PrimaryLight,
            Self::Document => BadgeVariant::SuccessLight,
            Self::Audio => BadgeVariant::DestructiveLight,
            Self::Video => BadgeVariant::InfoLight,
            Self::Featured => BadgeVariant::WarningLight,
        }
    }

    fn span(self) -> &'static str {
        if self == Self::Featured { "col-span-2 row-span-2" } else { "col-span-1 row-span-1" }
    }
}

#[derive(Clone, Copy)]
struct GridCard {
    id: &'static str,
    title: &'static str,
    description: &'static str,
    kind: Kind,
    size: &'static str,
}

const fn card(
    id: &'static str,
    title: &'static str,
    description: &'static str,
    kind: Kind,
    size: &'static str,
) -> GridCard {
    GridCard { id, title, description, kind, size }
}

const CARDS: [GridCard; 9] = [
    card("1", "Hero Image", "Main banner image", Kind::Image, "2.4 MB"),
    card("2", "Product Specs", "Technical documentation", Kind::Document, "1.2 MB"),
    card("3", "Demo Video", "Product demonstration", Kind::Video, "15.7 MB"),
    card("4", "Audio Guide", "Voice instructions", Kind::Audio, "8.3 MB"),
    card("5", "Gallery Photo 1", "Product view 1", Kind::Image, "3.1 MB"),
    card("6", "Gallery Photo 2", "Product view 2", Kind::Image, "2.8 MB"),
    card("7", "User Manual", "Installation guide", Kind::Document, "4.2 MB"),
    card("8", "Background Music", "Ambient soundtrack", Kind::Audio, "12.1 MB"),
    card("9", "Feature Highlight", "Key product features", Kind::Featured, "N/A"),
];

#[component]
pub fn CSortable2() -> impl IntoView {
    let items = RwSignal::new(CARDS.to_vec());
    let reorder = move |next: Vec<GridCard>| {
        let order: Vec<_> = next.iter().enumerate().map(|(at, item)| format!("{}. {}", at + 1, item.title)).collect();
        items.set(next);
        toast::success("Grid items reordered successfully!")
            .description(format!("New order: {}", order.join(", ")))
            .show();
    };
    view! {
        <div class="mx-auto w-full max-w-2xl space-y-6 p-4">
            <Sortable
                value=items
                on_value_change=reorder
                get_item_value=|item: &GridCard| item.id.to_string()
                strategy=SortableStrategy::Grid
                class="grid auto-rows-fr grid-cols-3 gap-3"
            >
                <For each=move || items.get() key=|item| item.id let:item>
                    <SortableItem value=item.id>
                        <div class=cn!(
                            "group bg-background border-border hover:bg-accent/50 rounded-md relative cursor-pointer border p-3 transition-colors",
                            item.kind.span(),
                            "flex min-h-[100px] flex-col"
                        )>
                            <SortableItemHandle class="text-muted-foreground hover:text-foreground absolute end-1.5 top-2.5 z-10 opacity-0 transition-opacity group-hover:opacity-100">
                                <Icon icon=lucide::GRIP_VERTICAL_ICON class="h-3.5 w-3.5" />
                            </SortableItemHandle>

                            <div class="min-w-0 flex-1">
                                <h4 class="truncate text-sm font-medium">{item.title}</h4>
                                <p class="text-muted-foreground mt-0.5 truncate text-xs">{item.description}</p>
                            </div>

                            <div class="mt-2 flex items-center justify-between">
                                <Badge variant=item.kind.color() size=BadgeSize::Sm>
                                    {item.kind.name()}
                                </Badge>
                                {(item.kind != Kind::Featured)
                                    .then(|| view! { <span class="text-muted-foreground text-xs">{item.size}</span> })}
                            </div>
                        </div>
                    </SortableItem>
                </For>
            </Sortable>
        </div>
    }
}
