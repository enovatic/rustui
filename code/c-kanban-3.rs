use leptos::prelude::*;
use rustui::icons::{IconData, lucide};
use rustui::*;

#[derive(Clone, Copy, PartialEq)]
struct Task {
    id: &'static str,
    title: &'static str,
    label: &'static str,
    color: BadgeVariant,
}

fn board() -> KanbanColumns<Task> {
    let task = |id, title, label, color| Task { id, title, label, color };
    vec![
        (
            "todo".to_string(),
            vec![
                task("1", "Design landing page", "Design", BadgeVariant::InfoLight),
                task("2", "Set up CI/CD pipeline", "DevOps", BadgeVariant::WarningLight),
                task("3", "Write unit tests", "Testing", BadgeVariant::SuccessLight),
            ],
        ),
        (
            "doing".to_string(),
            vec![
                task("4", "Implement auth flow", "Backend", BadgeVariant::PrimaryLight),
                task("5", "Create component library", "Frontend", BadgeVariant::DestructiveLight),
            ],
        ),
        ("done".to_string(), vec![task("6", "Project kickoff", "Planning", BadgeVariant::InfoLight)]),
    ]
}

/// Title, icon and icon classes of a column.
fn heading(id: &str) -> (&'static str, IconData, &'static str) {
    match id {
        "todo" => ("To Do", lucide::CIRCLE_ICON, "size-4"),
        "doing" => ("In Progress", lucide::CIRCLE_DOT_ICON, "text-muted-foreground size-4"),
        _ => ("Done", lucide::CIRCLE_CHECK_ICON, "size-4"),
    }
}

#[component]
fn TaskCard(task: Task) -> impl IntoView {
    view! {
        <KanbanItem value=task.id>
            <KanbanItemHandle>
                <Frame variant=FrameVariant::Ghost spacing=FrameSpacing::Sm class="p-0">
                    <FramePanel class="p-3">
                        <div class="flex flex-col gap-2">
                            <span class="text-sm font-medium">{task.title}</span>
                            <Badge variant=task.color size=BadgeSize::Sm class="w-fit">
                                {task.label}
                            </Badge>
                        </div>
                    </FramePanel>
                </Frame>
            </KanbanItemHandle>
        </KanbanItem>
    }
}

#[component]
fn TaskColumn(id: String, #[prop(into)] tasks: Signal<Vec<Task>>) -> impl IntoView {
    let (title, icon, icon_class) = heading(&id);
    view! {
        <KanbanColumn value=id.clone()>
            <Frame spacing=FrameSpacing::Sm class="h-full">
                <FrameHeader class="flex flex-row items-center gap-2">
                    <Icon icon class=icon_class />
                    <FrameTitle>{title}</FrameTitle>
                    <Badge variant=BadgeVariant::Outline size=BadgeSize::Sm class="ml-auto">
                        {move || tasks.read().len()}
                    </Badge>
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
pub fn CKanban3() -> impl IntoView {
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
