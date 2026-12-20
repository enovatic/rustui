use leptos::prelude::*;
use rustui::date::{TimeZone, use_today};
use rustui::*;

fn rollout() -> Vec<GanttResource> {
    let row = GanttResource::new;
    vec![
        GanttResource::group(
            "build",
            "Build",
            [row("kickoff", "Kickoff"), row("api", "API work"), row("frontend", "Frontend"), row("qa", "QA pass")],
        ),
        GanttResource::group(
            "rollout",
            "Rollout",
            [row("staging", "Staging deploy"), row("signoff", "Sign-off"), row("live", "Go live")],
        ),
    ]
}

/// Bars around the current week. `after` lists the events to finish first: each one sends an arrow.
fn bars(today: Date) -> Vec<ScheduleEvent> {
    let week = today.start_of_week(0);
    let day = |offset: i64| TimeZone::LOCAL.midnight(week.add_days(offset));
    let bar =
        |row: &str, title: &str, (start, days): (i64, i64), color: &str, after: &[&str], progress: Option<f64>| {
            ScheduleEvent {
                all_day: true,
                color: Some(format!("var(--color-{color}-500)")),
                resource_id: Some(row.to_string()),
                dependencies: after.iter().map(|id| id.to_string()).collect(),
                progress,
                ..ScheduleEvent::new(format!("bar-{row}"), title, day(start), day(start + days))
            }
        };
    vec![
        bar("kickoff", "Kickoff", (-9, 2), "blue", &[], Some(100.0)),
        bar("api", "API work", (-7, 5), "sky", &["bar-kickoff"], Some(80.0)),
        bar("frontend", "Frontend", (-4, 5), "violet", &["bar-kickoff"], Some(55.0)),
        // Waits for both tracks.
        bar("qa", "QA pass", (2, 3), "purple", &["bar-api", "bar-frontend"], Some(10.0)),
        bar("staging", "Staging deploy", (5, 2), "emerald", &["bar-qa"], None),
        // An event without duration is a milestone, drawn as a diamond.
        bar("signoff", "Sign-off", (8, 0), "amber", &["bar-staging"], None),
        bar("live", "Go live", (9, 1), "teal", &["bar-signoff"], None),
    ]
}

#[component]
pub fn CGantt7() -> impl IntoView {
    let today = use_today();
    view! {
        <div class="w-full p-4">
            <Card class="w-full py-0">
                <CardContent class="p-0">
                    <Gantt
                        default_events=Signal::derive(move || bars(today.get()))
                        resources=rollout()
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
