use leptos::prelude::*;
use rustui::*;

#[derive(Clone, Copy, PartialEq)]
struct Task {
    id: &'static str,
    title: &'static str,
    assignee: &'static str,
    avatar: &'static str,
    progress: u8,
}

fn board() -> KanbanColumns<Task> {
    vec![
        (
            "planning".to_string(),
            vec![Task {
                id: "1",
                title: "Research competitors",
                assignee: "Alex J.",
                avatar: "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80",
                progress: 20,
            }],
        ),
        (
            "active".to_string(),
            vec![
                Task {
                    id: "2",
                    title: "Build dashboard",
                    assignee: "Sarah C.",
                    avatar: "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
                    progress: 65,
                },
                Task {
                    id: "3",
                    title: "API integration",
                    assignee: "David K.",
                    avatar: "https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80",
                    progress: 40,
                },
            ],
        ),
        (
            "completed".to_string(),
            vec![Task {
                id: "4",
                title: "Setup repository",
                assignee: "Emma W.",
                avatar: "https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80",
                progress: 100,
            }],
        ),
    ]
}

fn description(id: &str) -> &'static str {
    match id {
        "planning" => "Tasks being scoped",
        "active" => "Currently in development",
        _ => "Finished and deployed",
    }
}

#[component]
fn TaskCard(task: Task) -> impl IntoView {
    view! {
        <KanbanItem value=task.id>
            <KanbanItemHandle>
                <Frame variant=FrameVariant::Ghost spacing=FrameSpacing::Xs class="p-0">
                    <FramePanel class="space-y-3 p-3">
                        <p class="text-sm font-medium">{task.title}</p>
                        <Progress value=f64::from(task.progress) class="[&_[data-slot=progress-track]]:h-1" />
                        <div class="flex items-center justify-between">
                            <div class="flex items-center gap-1.5">
                                <Avatar class="size-5">
                                    <AvatarImage src=task.avatar alt=task.assignee />
                                    <AvatarFallback class="text-[9px]">{&task.assignee[..1]}</AvatarFallback>
                                </Avatar>
                                <span class="text-muted-foreground text-xs">{task.assignee}</span>
                            </div>
                            <span class="text-muted-foreground text-xs">{task.progress} "%"</span>
                        </div>
                    </FramePanel>
                </Frame>
            </KanbanItemHandle>
        </KanbanItem>
    }
}

#[component]
fn TaskColumn(id: String, #[prop(into)] tasks: Signal<Vec<Task>>) -> impl IntoView {
    let title = id.clone();
    let description = description(&id);
    view! {
        <KanbanColumn value=id.clone()>
            <Frame stacked=true spacing=FrameSpacing::Sm class="h-full">
                <FrameHeader>
                    <div class="flex items-center justify-between">
                        <FrameTitle class="capitalize">{title}</FrameTitle>
                        <Badge variant=BadgeVariant::Outline size=BadgeSize::Sm>
                            {move || tasks.read().len()}
                        </Badge>
                    </div>
                    <FrameDescription>{description}</FrameDescription>
                </FrameHeader>
                <KanbanColumnContent value=id class="flex flex-col gap-2 p-0.5">
                    <For each=move || tasks.get() key=|task| task.id let:task>
                        <TaskCard task />
                    </For>
                </KanbanColumnContent>
            </Frame>
        </KanbanColumn>
    }
}

#[component]
pub fn CKanban4() -> impl IntoView {
    let columns = RwSignal::new(board());
    let tasks_of = move |id: String| {
        Memo::new(move |_| {
            columns.with(|columns| {
                let column = columns.iter().find(|(column, _)| *column == id);
                column.map(|(_, tasks)| tasks.clone()).unwrap_or_default()
            })
        })
    };
    view! {
        <Kanban
            value=columns
            on_value_change=move |next| columns.set(next)
            get_item_value=|task: &Task| task.id.to_string()
        >
            <KanbanBoard class="grid auto-rows-fr grid-cols-3">
                <For each=move || columns.get() key=|(id, _)| id.clone() let((id, _))>
                    <TaskColumn id=id.clone() tasks=tasks_of(id) />
                </For>
            </KanbanBoard>
            <KanbanOverlay class="bg-muted/10 rounded-md border-2 border-dashed" />
        </Kanban>
    }
}
