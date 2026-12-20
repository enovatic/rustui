use leptos::prelude::*;
use rustui::date::{TimeZone, use_today};
use rustui::icons::lucide;
use rustui::*;

/// Teammates grouped by squad.
fn teams() -> Vec<GanttResource> {
    vec![
        GanttResource::group(
            "product-squad",
            "Product Squad",
            [GanttResource::new("ada", "Ada Lovelace"), GanttResource::new("alan", "Alan Turing")],
        ),
        GanttResource::group(
            "design-squad",
            "Design Squad",
            [GanttResource::new("grace", "Grace Hopper"), GanttResource::new("linus", "Linus Torvalds")],
        ),
    ]
}

/// Row id, initials and photo of each teammate. The initials show until the photo is there.
const PEOPLE: [(&str, &str, &str); 4] = [
    ("ada", "AL", "https://randomuser.me/api/portraits/women/44.jpg"),
    ("alan", "AT", "https://randomuser.me/api/portraits/men/32.jpg"),
    ("grace", "GH", "https://randomuser.me/api/portraits/women/68.jpg"),
    ("linus", "LT", "https://randomuser.me/api/portraits/men/54.jpg"),
];

/// Title and color of the assignments the button adds.
const TASKS: [(&str, &str); 4] =
    [("Bug triage", "amber"), ("Code review", "rose"), ("Spec draft", "teal"), ("Pairing", "indigo")];

/// An assignment whose `start` counts days from the Sunday of the current week.
fn assignment(today: Date, id: &str, row: &str, title: &str, start: i64, days: i64, color: &str) -> ScheduleEvent {
    let day = |offset: i64| TimeZone::LOCAL.midnight(today.start_of_week(0).add_days(offset));
    ScheduleEvent {
        all_day: true,
        color: Some(format!("var(--color-{color}-500)")),
        resource_id: Some(row.to_string()),
        ..ScheduleEvent::new(id, title, day(start), day(start + days))
    }
}

fn assignments(today: Date) -> Vec<ScheduleEvent> {
    vec![
        assignment(today, "bar-ada", "ada", "Checkout API", -1, 3, "blue"),
        assignment(today, "bar-alan", "alan", "Search Indexing", 0, 3, "sky"),
        assignment(today, "bar-grace", "grace", "Dashboard Redesign", 1, 3, "violet"),
        assignment(today, "bar-linus", "linus", "Infra Migration", -2, 3, "purple"),
    ]
}

/// Squads show their name, people add a photo.
fn row_label(row: GanttRow) -> AnyView {
    let resource = row.resource;
    let name = resource.title.clone();
    let alt = name.clone();
    let Some((_, initials, photo)) = PEOPLE.iter().find(|(id, ..)| *id == resource.id) else {
        return view! { <span class="truncate">{name}</span> }.into_any();
    };
    view! {
        <span class="flex min-w-0 items-center gap-2">
            <Avatar class="size-5">
                <AvatarImage src=*photo alt=alt />
                <AvatarFallback class="text-[10px]">{*initials}</AvatarFallback>
            </Avatar>
            <span class="truncate">{name}</span>
        </span>
    }
    .into_any()
}

#[component]
pub fn CGantt4() -> impl IntoView {
    let today = use_today();
    let gantt = GanttApi::new();
    let added = StoredValue::new(0);
    // Give a two-day task to the next teammate. Tasks of one person that overlap stack in their row.
    let add_assignment = move |_| {
        let count = added.get_value();
        added.set_value(count + 1);
        let (person, ..) = PEOPLE[count % PEOPLE.len()];
        let (title, color) = TASKS[count % TASKS.len()];
        let start = (count % 5) as i64 + 1;
        let id = format!("bar-extra-{count}");
        gantt.add_event(assignment(today.get_untracked(), &id, person, title, start, 2, color));
    };
    view! {
        <div class="w-full p-4">
            <Card class="w-full py-0">
                <CardContent class="p-0">
                    <Gantt
                        default_events=Signal::derive(move || assignments(today.get()))
                        resources=teams()
                        default_scale=GanttScale::Week
                        api=gantt
                        // Shade the weekends, so that booked working days stand out.
                        off_days=OffDays::from(true)
                        tree_panel=GanttTreePanel { width: 220.0, ..GanttTreePanel::default() }
                        render_resource_label=row_label
                        class="h-[440px] w-full"
                    >
                        <div class="flex flex-wrap items-center gap-2 border-b pe-3">
                            <GanttNav class="min-w-0 flex-1 border-b-0" />
                            <GanttToolbar>
                                <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on:click=add_assignment>
                                    <Icon icon=lucide::PLUS_ICON class="size-4" />
                                    "Add assignment"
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
