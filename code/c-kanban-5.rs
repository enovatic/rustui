use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[derive(Clone, Copy, PartialEq)]
struct Feature {
    id: &'static str,
    title: &'static str,
    description: &'static str,
    progress: u8,
    votes: u32,
}

fn roadmap() -> KanbanColumns<Feature> {
    let feature = |id, title, description, progress, votes| Feature { id, title, description, progress, votes };
    vec![
        (
            "planned".to_string(),
            vec![
                feature("f1", "AI-powered search", "Natural language search across all content", 0, 142),
                feature("f2", "Custom webhooks", "User-configurable webhook endpoints", 0, 98),
            ],
        ),
        (
            "building".to_string(),
            vec![
                feature("f3", "Real-time collaboration", "Multi-user editing with presence indicators", 65, 234),
                feature("f4", "API v2 migration", "RESTful API with OpenAPI 3.0 spec", 40, 176),
            ],
        ),
        (
            "shipped".to_string(),
            vec![
                feature("f6", "Dark mode", "System-aware theme with manual override", 100, 456),
                feature("f7", "Export to CSV", "Bulk data export with custom fields", 100, 189),
            ],
        ),
    ]
}

/// Title and dot color of a column.
fn heading(id: &str) -> (&'static str, &'static str) {
    match id {
        "planned" => ("Planned", "bg-blue-500"),
        "building" => ("Building", "bg-yellow-500"),
        _ => ("Shipped", "bg-green-500"),
    }
}

#[component]
fn FeatureCard(feature: Feature) -> impl IntoView {
    view! {
        <KanbanItem value=feature.id>
            <KanbanItemHandle>
                <Frame variant=FrameVariant::Ghost spacing=FrameSpacing::Sm class="p-0">
                    <FramePanel class="p-3">
                        <div class="flex flex-col gap-2.5">
                            <span class="text-sm font-medium">{feature.title}</span>
                            <p class="text-muted-foreground line-clamp-2 text-xs">{feature.description}</p>
                            <Progress value=f64::from(feature.progress) class="h-1.5" />
                            <div class="flex items-center justify-between">
                                <span class="text-muted-foreground text-[10px] tabular-nums">
                                    {feature.progress} "% complete"
                                </span>
                                <div class="flex items-center gap-1">
                                    <Icon icon=lucide::ARROW_UP_ICON class="text-muted-foreground size-3" />
                                    <span class="text-muted-foreground text-xs tabular-nums">{feature.votes}</span>
                                </div>
                            </div>
                        </div>
                    </FramePanel>
                </Frame>
            </KanbanItemHandle>
        </KanbanItem>
    }
}

#[component]
fn FeatureColumn(id: String, #[prop(into)] features: Signal<Vec<Feature>>) -> impl IntoView {
    let (title, color) = heading(&id);
    view! {
        <KanbanColumn value=id.clone()>
            <Frame spacing=FrameSpacing::Sm class="h-full">
                <FrameHeader class="flex flex-row items-center gap-2">
                    <div class=cn!("size-2 rounded-full", color) />
                    <FrameTitle class="capitalize">{title}</FrameTitle>
                    <Badge variant=BadgeVariant::Outline size=BadgeSize::Sm class="ml-auto">
                        {move || features.read().len()}
                    </Badge>
                </FrameHeader>
                <KanbanColumnContent value=id class="flex flex-col gap-2 p-0.5">
                    <For each=move || features.get() key=|feature| feature.id let:feature>
                        <FeatureCard feature />
                    </For>
                </KanbanColumnContent>
            </Frame>
        </KanbanColumn>
    }
}

#[component]
pub fn CKanban5() -> impl IntoView {
    let columns = RwSignal::new(roadmap());
    let features_of = move |id: String| {
        Memo::new(move |_| {
            columns.with(|columns| {
                let column = columns.iter().find(|(column, _)| *column == id);
                column.map(|(_, features)| features.clone()).unwrap_or_default()
            })
        })
    };
    view! {
        <Kanban
            value=columns
            on_value_change=move |next| columns.set(next)
            get_item_value=|feature: &Feature| feature.id.to_string()
        >
            <KanbanBoard class="grid grid-cols-3">
                <For each=move || columns.get() key=|(id, _)| id.clone() let((id, _))>
                    <FeatureColumn id=id.clone() features=features_of(id) />
                </For>
            </KanbanBoard>
            <KanbanOverlay class="bg-muted/10 rounded-md border-2 border-dashed" />
        </Kanban>
    }
}
