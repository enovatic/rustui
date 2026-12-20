use futures::channel::oneshot;
use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;
use std::time::Duration;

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
            Self::Low => BadgeVariant::WarningLight,
            Self::Medium => BadgeVariant::PrimaryLight,
            Self::High => BadgeVariant::DestructiveLight,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Task {
    id: &'static str,
    title: &'static str,
    priority: Priority,
}

fn board() -> KanbanColumns<Task> {
    let task = |id, title, priority| Task { id, title, priority };
    vec![
        (
            "todo".to_string(),
            vec![
                task("1", "Add authentication", Priority::High),
                task("2", "Create API endpoints", Priority::Medium),
                task("3", "Write documentation", Priority::Low),
            ],
        ),
        (
            "inProgress".to_string(),
            vec![
                task("4", "Design system updates", Priority::High),
                task("5", "Implement dark mode", Priority::Medium),
            ],
        ),
        ("done".to_string(), vec![task("6", "Setup project", Priority::Low)]),
    ]
}

fn column_title(id: &str) -> &'static str {
    match id {
        "todo" => "To Do",
        "inProgress" => "In Progress",
        _ => "Done",
    }
}

/// Simulated backend. Replace it with a call to your server.
/// It refuses about one save in four, so that the rollback is easy to see.
async fn persist_board() -> Result<(), &'static str> {
    let (answer, answered) = oneshot::channel();
    let reply = move || {
        let _ = answer.send(if js_sys::Math::random() < 0.25 { Err("Network error") } else { Ok(()) });
    };
    set_timeout(reply, Duration::from_millis(700));
    answered.await.unwrap_or(Err("Network error"))
}

#[component]
fn TaskCard(task: Task) -> impl IntoView {
    view! {
        <KanbanItem value=task.id>
            <KanbanItemHandle>
                <Card>
                    <CardContent class="flex items-center justify-between gap-2">
                        <span class="line-clamp-1 text-sm font-medium">{task.title}</span>
                        <Badge
                            variant=task.priority.color()
                            class="pointer-events-none h-5 shrink-0 rounded-sm px-1.5 text-xs capitalize"
                        >
                            {task.priority.name()}
                        </Badge>
                    </CardContent>
                </Card>
            </KanbanItemHandle>
        </KanbanItem>
    }
}

#[component]
fn TaskColumn(id: String, #[prop(into)] tasks: Signal<Vec<Task>>) -> impl IntoView {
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
                    <KanbanColumnContent value=id class="flex flex-col gap-2.5">
                        <For each=move || tasks.get() key=|task| task.id let:task>
                            <TaskCard task />
                        </For>
                    </KanbanColumnContent>
                </CardContent>
            </Card>
        </KanbanColumn>
    }
}

#[component]
pub fn CKanban6() -> impl IntoView {
    let columns = RwSignal::new(board());
    let tasks_of = move |id: String| {
        Memo::new(move |_| {
            columns.with(|columns| {
                let column = columns.iter().find(|(column, _)| *column == id);
                column.map(|(_, tasks)| tasks.clone()).unwrap_or_default()
            })
        })
    };
    // Called once per drag, never during the preview. The board already shows the new order:
    // `previous_value` is all that is needed to roll back.
    let save = move |commit: KanbanCommit<Task>| {
        let label = match commit.kind {
            KanbanKind::Column => format!("Reordered \"{}\"", column_title(&commit.active_container)),
            KanbanKind::Item => format!("Moved to \"{}\"", column_title(&commit.over_container)),
        };
        toast::promise(persist_board(), toast::loading("Saving board..."), move |answer| match answer {
            Ok(()) => toast::success(label),
            Err(_) => {
                columns.set(commit.previous_value);
                toast::error("Could not save. Board restored.")
            }
        });
    };
    view! {
        <Kanban
            value=columns
            on_value_change=move |next| columns.set(next)
            get_item_value=|task: &Task| task.id.to_string()
            on_value_commit=save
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
