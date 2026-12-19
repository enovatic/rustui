use leptos::prelude::*;
use rustui::date::{Moment, TimeZone, use_today};
use rustui::*;

/// Midnight, counted in days from the Sunday of the current week.
fn day(today: Date, offset: i64) -> Moment {
    TimeZone::LOCAL.midnight(today.start_of_week(0).add_days(offset))
}

/// Delivery plan. A row can be planned too: the band behind Implementation is the time booked for the whole phase.
fn phases(today: Date) -> Vec<GanttResource> {
    let row = GanttResource::new;
    let build = [
        row("integration", "API integration"),
        row("migration", "Data migration"),
        row("hardening", "Security hardening"),
    ];
    vec![
        GanttResource::group(
            "discovery",
            "Discovery",
            [row("kickoff", "Kickoff workshop"), row("requirements", "Requirements")],
        ),
        GanttResource {
            baseline: Some(MomentRange::new(day(today, -3), day(today, 6))),
            ..GanttResource::group("implementation", "Implementation", build)
        },
        GanttResource::group("launch", "Launch", [row("handover", "Handover")]),
    ]
}

/// Actual dates against the plan. Both are given as a first day and a number of days.
fn bars(today: Date) -> Vec<ScheduleEvent> {
    let range = |(start, days): (i64, i64)| MomentRange::new(day(today, start), day(today, start + days));
    let bar = |row: &str, title: &str, actual, planned, color: &str, progress: Option<f64>| {
        let MomentRange { start, end } = range(actual);
        ScheduleEvent {
            baseline: Some(range(planned)),
            all_day: true,
            color: Some(format!("var(--color-{color}-500)")),
            resource_id: Some(row.to_string()),
            progress,
            ..ScheduleEvent::new(format!("bar-{row}"), title, start, end)
        }
    };
    vec![
        // Delivered as planned.
        bar("kickoff", "Kickoff workshop", (-9, 2), (-9, 2), "blue", Some(100.0)),
        // Took a day more.
        bar("requirements", "Requirements", (-7, 4), (-7, 3), "sky", Some(100.0)),
        // Started a day late, and stayed late.
        bar("integration", "API integration", (-2, 5), (-3, 5), "violet", Some(60.0)),
        // A day ahead.
        bar("migration", "Data migration", (1, 3), (1, 4), "emerald", Some(30.0)),
        // Slipped on both ends.
        bar("hardening", "Security hardening", (4, 4), (3, 3), "teal", Some(0.0)),
        // Planned as a milestone: no duration, hence the diamond.
        bar("handover", "Handover", (9, 1), (8, 0), "amber", None),
    ]
}

#[component]
pub fn CGantt6() -> impl IntoView {
    let today = use_today();
    view! {
        <div class="w-full p-4">
            <Card class="w-full py-0">
                <CardContent class="p-0">
                    // The plan stays in place when a bar is dragged, and the tooltip of the bar tells both.
                    <Gantt
                        default_events=Signal::derive(move || bars(today.get()))
                        resources=Signal::derive(move || phases(today.get()))
                        default_scale=GanttScale::Month
                        schedule_mode=GanttScheduleMode::Single
                        tree_panel=GanttTreePanel { width: 240.0, ..GanttTreePanel::default() }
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
