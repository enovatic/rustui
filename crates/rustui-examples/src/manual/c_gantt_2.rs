use leptos::prelude::*;
use rustui::date::{TimeZone, use_today};
use rustui::*;

/// Two-level task tree. Bars attach to the leaf rows by id.
fn tasks() -> Vec<GanttResource> {
    vec![
        GanttResource::group(
            "planning",
            "Planning",
            [GanttResource::new("brief", "Project brief"), GanttResource::new("scope", "Scope review")],
        ),
        GanttResource::group(
            "design",
            "Design",
            [GanttResource::new("wireframes", "Wireframes"), GanttResource::new("visual-design", "Visual design")],
        ),
        GanttResource::group(
            "build",
            "Build",
            [
                GanttResource::new("frontend", "Frontend"),
                GanttResource::new("backend", "Backend"),
                GanttResource::new("qa", "QA pass"),
            ],
        ),
    ]
}

/// Bars around the current week. `start` counts days from its Sunday.
fn bars(today: Date) -> Vec<ScheduleEvent> {
    let week = today.start_of_week(0);
    let day = |offset: i64| TimeZone::LOCAL.midnight(week.add_days(offset));
    let bar = |row: &str, title: &str, start: i64, days: i64, color: &str, progress: Option<f64>| ScheduleEvent {
        all_day: true,
        color: Some(format!("var(--color-{color}-500)")),
        resource_id: Some(row.to_string()),
        progress,
        ..ScheduleEvent::new(format!("bar-{row}"), title, day(start), day(start + days))
    };
    vec![
        bar("brief", "Project brief", -9, 3, "blue", Some(100.0)),
        bar("scope", "Scope review", -6, 2, "sky", Some(100.0)),
        bar("wireframes", "Wireframes", -4, 4, "violet", Some(80.0)),
        bar("visual-design", "Visual design", 0, 5, "purple", Some(35.0)),
        bar("frontend", "Frontend", 3, 7, "emerald", Some(10.0)),
        bar("backend", "Backend", 5, 6, "teal", None),
        bar("qa", "QA pass", 12, 4, "amber", None),
    ]
}

#[component]
pub fn CGantt2() -> impl IntoView {
    let today = use_today();
    let rows = RwSignal::new(tasks());
    view! {
        <div class="w-full p-4">
            <Card class="w-full py-0">
                <CardContent class="p-0">
                    // With `on_resource_reorder`, each row gets a grip. The proposal holds the whole tree, already sorted.
                    <Gantt
                        default_events=Signal::derive(move || bars(today.get()))
                        resources=rows
                        default_scale=GanttScale::Month
                        tree_panel=GanttTreePanel { width: 240.0, ..GanttTreePanel::default() }
                        on_resource_reorder=move |proposal: GanttReorder| rows.set(proposal.resources)
                        class="h-[480px] w-full"
                    >
                        <GanttNav />
                        <GanttView />
                    </Gantt>
                </CardContent>
            </Card>
        </div>
    }
}
