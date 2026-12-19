use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[derive(Clone, Copy, PartialEq)]
enum Priority {
    Low,
    Medium,
    High,
}

impl Priority {
    fn name(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
        }
    }

    fn color(self) -> BadgeVariant {
        match self {
            Self::Low => BadgeVariant::WarningOutline,
            Self::Medium => BadgeVariant::PrimaryOutline,
            Self::High => BadgeVariant::DestructiveOutline,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Task {
    id: &'static str,
    title: &'static str,
    priority: Priority,
    assignee: &'static str,
    avatar: &'static str,
    due_date: &'static str,
}

fn board() -> KanbanColumns<Task> {
    vec![
        (
            "backlog".to_string(),
            vec![
                Task {
                    id: "1",
                    title: "Add authentication",
                    priority: Priority::High,
                    assignee: "Alex Johnson",
                    avatar: "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80",
                    due_date: "Jan 10, 2025",
                },
                Task {
                    id: "2",
                    title: "Create API endpoints",
                    priority: Priority::Medium,
                    assignee: "Sarah Chen",
                    avatar: "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
                    due_date: "Jan 15, 2025",
                },
                Task {
                    id: "3",
                    title: "Write documentation",
                    priority: Priority::Low,
                    assignee: "Michael Rodriguez",
                    avatar: "https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80",
                    due_date: "Jan 20, 2025",
                },
            ],
        ),
        (
            "inProgress".to_string(),
            vec![
                Task {
                    id: "4",
                    title: "Design system updates",
                    priority: Priority::High,
                    assignee: "Emma Wilson",
                    avatar: "https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80",
                    due_date: "Aug 25, 2025",
                },
                Task {
                    id: "5",
                    title: "Implement dark mode",
                    priority: Priority::Medium,
                    assignee: "David Kim",
                    avatar: "https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80",
                    due_date: "Aug 25, 2025",
                },
            ],
        ),
        (
            "done".to_string(),
            vec![
                Task {
                    id: "7",
                    title: "Setup project",
                    priority: Priority::High,
                    assignee: "Aron Thompson",
                    avatar: "https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80",
                    due_date: "Sep 25, 2025",
                },
                Task {
                    id: "8",
                    title: "Initial commit",
                    priority: Priority::Low,
                    assignee: "James Brown",
                    avatar: "https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80",
                    due_date: "Sep 20, 2025",
                },
            ],
        ),
    ]
}

fn column_title(id: &str) -> &'static str {
    match id {
        "backlog" => "Backlog",
        "inProgress" => "In Progress",
        _ => "Done",
    }
}

#[component]
fn TaskCard(task: Task, #[prop(optional)] as_handle: bool) -> impl IntoView {
    let content = move || {
        view! {
            <Card>
                <CardContent class="flex flex-col gap-2.5">
                    <div class="flex items-center justify-between gap-2">
                        <span class="line-clamp-1 text-sm font-medium">{task.title}</span>
                        <Badge
                            variant=task.priority.color()
                            class="pointer-events-none h-5 shrink-0 rounded-sm px-1.5 text-[11px] capitalize"
                        >
                            {task.priority.name()}
                        </Badge>
                    </div>
                    <div class="text-muted-foreground flex items-center justify-between text-xs">
                        <div class="flex items-center gap-1">
                            <Avatar class="size-4">
                                <AvatarImage src=task.avatar />
                                <AvatarFallback>{&task.assignee[..1]}</AvatarFallback>
                            </Avatar>
                            <span class="line-clamp-1">{task.assignee}</span>
                        </div>
                        <time class="text-[10px] whitespace-nowrap tabular-nums">{task.due_date}</time>
                    </div>
                </CardContent>
            </Card>
        }
    };
    view! {
        <KanbanItem value=task.id>
            {if as_handle {
                view! { <KanbanItemHandle>{content()}</KanbanItemHandle> }.into_any()
            } else {
                content().into_any()
            }}
        </KanbanItem>
    }
}

#[component]
fn TaskColumn(
    id: String,
    #[prop(into)] tasks: Signal<Vec<Task>>,
    #[prop(default = true)] as_handle: bool,
) -> impl IntoView {
    let title = column_title(&id);
    view! {
        <KanbanColumn value=id.clone()>
            <Card class="mb-2.5">
                <CardHeader class="flex items-center justify-between">
                    <div class="flex items-center gap-2.5">
                        <span class="text-sm font-semibold">{title}</span>
                        <Badge variant=BadgeVariant::Outline>{move || tasks.read().len()}</Badge>
                    </div>
                    <KanbanColumnHandle render=button_as(ButtonVariant::Ghost, ButtonSize::IconXs)>
                        <Icon icon=lucide::GRIP_VERTICAL_ICON />
                    </KanbanColumnHandle>
                </CardHeader>
                <CardContent>
                    <KanbanColumnContent value=id class="flex flex-col gap-2.5 p-0.5">
                        <For each=move || tasks.get() key=|task| task.id let:task>
                            <TaskCard task as_handle />
                        </For>
                    </KanbanColumnContent>
                </CardContent>
            </Card>
        </KanbanColumn>
    }
}

#[component]
pub fn CKanban2() -> impl IntoView {
    let columns = RwSignal::new(board());
    let tasks_of = move |id: String| {
        Memo::new(move |_| {
            columns.with(|columns| {
                let column = columns.iter().find(|(column, _)| *column == id);
                column.map(|(_, tasks)| tasks.clone()).unwrap_or_default()
            })
        })
    };
    let copy = move |held: KanbanHeld| match held.kind {
        KanbanKind::Column => {
            view! { <TaskColumn id=held.value.clone() tasks=tasks_of(held.value) as_handle=false /> }.into_any()
        }
        KanbanKind::Item => {
            let task = columns.with_untracked(|columns| {
                columns.iter().flat_map(|(_, tasks)| tasks).find(|task| task.id == held.value).copied()
            });
            task.map(|task| view! { <TaskCard task /> }).into_any()
        }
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
            <KanbanOverlay content=copy />
        </Kanban>
    }
}
