use leptos::prelude::*;
use rustui::date::{TimeZone, use_today};
use rustui::icons::lucide;
use rustui::*;

/// Photo of each owner. Without one, their initials show.
const PHOTOS: [(&str, &str); 6] = [
    ("Ada Lovelace", "https://randomuser.me/api/portraits/women/44.jpg"),
    ("Grace Hopper", "https://randomuser.me/api/portraits/women/68.jpg"),
    ("Alan Turing", "https://randomuser.me/api/portraits/men/32.jpg"),
    ("Linus Torvalds", "https://randomuser.me/api/portraits/men/54.jpg"),
    ("Katherine Johnson", "https://randomuser.me/api/portraits/women/90.jpg"),
    ("Margaret Hamilton", "https://randomuser.me/api/portraits/women/12.jpg"),
];

/// "Ada Lovelace" gives "AL", "Unassigned" gives "UN".
fn initials(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    let letters: String = match words.as_slice() {
        [] => "?".to_string(),
        [only] => only.chars().take(2).collect(),
        [first, .., last] => first.chars().take(1).chain(last.chars().take(1)).collect(),
    };
    letters.to_uppercase()
}

#[derive(Clone, Copy, PartialEq)]
enum Status {
    Done,
    InProgress,
    NotStarted,
}

impl Status {
    fn label(self) -> &'static str {
        match self {
            Self::Done => "Done",
            Self::InProgress => "In progress",
            Self::NotStarted => "Not started",
        }
    }

    fn color(self) -> BadgeVariant {
        match self {
            Self::Done => BadgeVariant::SuccessLight,
            Self::InProgress => BadgeVariant::WarningLight,
            Self::NotStarted => BadgeVariant::Secondary,
        }
    }
}

fn phases() -> Vec<GanttResource> {
    let row = GanttResource::new;
    vec![
        GanttResource::group(
            "planning",
            "Planning",
            [row("requirements", "Requirements"), row("design-phase", "Design")],
        ),
        GanttResource::group("build", "Build", [row("frontend", "Frontend"), row("backend", "Backend")]),
        GanttResource::group("launch", "Launch", [row("qa", "QA & Testing"), row("rollout", "Rollout")]),
    ]
}

/// Row id, owner and status of each task.
fn details() -> Vec<(String, &'static str, Status)> {
    let of = |id: &str, owner, status| (id.to_string(), owner, status);
    vec![
        of("requirements", "Ada Lovelace", Status::Done),
        of("design-phase", "Grace Hopper", Status::Done),
        of("frontend", "Alan Turing", Status::InProgress),
        of("backend", "Linus Torvalds", Status::InProgress),
        of("qa", "Katherine Johnson", Status::NotStarted),
        of("rollout", "Margaret Hamilton", Status::NotStarted),
    ]
}

/// A bar whose `start` counts days from the Sunday of the current week.
fn bar(today: Date, row: &str, title: &str, start: i64, days: i64, color: &str, progress: f64) -> ScheduleEvent {
    let day = |offset: i64| TimeZone::LOCAL.midnight(today.start_of_week(0).add_days(offset));
    ScheduleEvent {
        all_day: true,
        color: Some(format!("var(--color-{color})")),
        resource_id: Some(row.to_string()),
        progress: Some(progress),
        ..ScheduleEvent::new(format!("bar-{row}"), title, day(start), day(start + days))
    }
}

fn bars(today: Date) -> Vec<ScheduleEvent> {
    vec![
        bar(today, "requirements", "Requirements", -10, 8, "blue-500", 100.0),
        bar(today, "design-phase", "Design", -8, 8, "sky-500", 100.0),
        bar(today, "frontend", "Frontend", -2, 10, "violet-500", 60.0),
        bar(today, "backend", "Backend", 0, 10, "purple-500", 45.0),
        bar(today, "qa", "QA & Testing", 8, 8, "amber-500", 0.0),
        bar(today, "rollout", "Rollout", 14, 5, "emerald-500", 0.0),
    ]
}

#[component]
fn Owner(name: &'static str) -> impl IntoView {
    let photo = PHOTOS.iter().find(|(owner, _)| *owner == name).map(|(_, photo)| *photo);
    view! {
        <span class="flex min-w-0 items-center gap-2">
            <Avatar class="size-5 shrink-0">
                {photo.map(|photo| view! { <AvatarImage src=photo alt=name /> })}
                <AvatarFallback class="text-[10px]">{initials(name)}</AvatarFallback>
            </Avatar>
            <span class="truncate">{name}</span>
        </span>
    }
}

#[component]
pub fn CGantt5() -> impl IntoView {
    let today = use_today();
    let gantt = GanttApi::new();
    let rows = RwSignal::new(phases());
    let tasks = RwSignal::new(details());
    let added = StoredValue::new(0);
    let task = move |row: GanttRow| {
        let found = tasks.with(|tasks| tasks.iter().find(|(id, ..)| *id == row.resource.id).cloned());
        found.map(|(_, owner, status)| (owner, status))
    };
    let owner = move |row| task(row).map(|(owner, _)| view! { <Owner name=owner /> });
    let status = move |row| {
        task(row).map(|(_, status)| {
            view! {
                <Badge variant=status.color() size=BadgeSize::Sm>
                    {status.label()}
                </Badge>
            }
        })
    };
    let columns = vec![
        GanttColumn::new("owner", "Owner", owner).width(130.0),
        GanttColumn::new("status", "Status", status).width(100.0),
    ];
    // Add a row at the end of the launch phase, then its owner, its status and its bar.
    let add_task = move |_| {
        let count = added.get_value() + 1;
        added.set_value(count);
        let (id, title) = (format!("task-{count}"), format!("New task {count}"));
        rows.update(|rows| {
            if let Some(launch) = rows.iter_mut().find(|phase| phase.id == "launch") {
                launch.children.push(GanttResource::new(id.clone(), title.clone()));
            }
        });
        tasks.update(|tasks| tasks.push((id.clone(), "Unassigned", Status::NotStarted)));
        gantt.add_event(bar(today.get_untracked(), &id, &title, count % 6 - 2, 5, "slate-400", 0.0));
    };
    view! {
        <div class="w-full p-4">
            <Card class="w-full py-0">
                <CardContent class="p-0">
                    <Gantt
                        default_events=Signal::derive(move || bars(today.get()))
                        resources=rows
                        default_scale=GanttScale::Month
                        api=gantt
                        // A report: the plan can't be changed by dragging.
                        default_interactions=ScheduleInteractions::NONE
                        columns=columns
                        tree_panel=GanttTreePanel {
                            width: 400.0,
                            name_column_width: 150.0,
                            ..GanttTreePanel::default()
                        }
                        class="h-[500px] w-full"
                    >
                        <div class="flex flex-wrap items-center gap-2 border-b pe-3">
                            <GanttNav class="min-w-0 flex-1 border-b-0" />
                            <GanttToolbar>
                                <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on:click=add_task>
                                    <Icon icon=lucide::PLUS_ICON class="size-4" />
                                    "Add task"
                                </Button>
                            </GanttToolbar>
                        </div>
                        <GanttView />
                    </Gantt>
                </CardContent>
            </Card>
        </div>
    }
}
