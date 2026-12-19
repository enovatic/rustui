use leptos::prelude::*;
use rustui::date::{TimeZone, use_today};
use rustui::icons::lucide;
use rustui::*;

/// Workstreams and their initiatives. The backlog rows start empty.
fn roadmap() -> Vec<GanttResource> {
    let row = GanttResource::new;
    vec![
        GanttResource::group("platform", "Platform", [row("auth-revamp", "Auth Revamp"), row("api-v2", "API v2")]),
        GanttResource::group(
            "growth",
            "Growth",
            [row("onboarding", "Onboarding Flow"), row("referrals", "Referral Program")],
        ),
        GanttResource::group(
            "design-system",
            "Design System",
            [row("tokens", "Design Tokens"), row("components", "Component Library")],
        ),
        GanttResource::group(
            "backlog",
            "Backlog",
            [row("search", "Search Revamp"), row("billing", "Billing v2"), row("mobile", "Mobile App")],
        ),
    ]
}

/// Backlog initiatives: id, title and color. Each click schedules the next one.
const BACKLOG: [(&str, &str, &str); 3] =
    [("search", "Search Revamp", "rose"), ("billing", "Billing v2", "amber"), ("mobile", "Mobile App", "cyan")];

/// A bar whose `start` counts days from the Sunday of the current week.
fn bar(
    today: Date,
    row: &str,
    title: &str,
    start: i64,
    days: i64,
    color: &str,
    progress: Option<f64>,
) -> ScheduleEvent {
    let day = |offset: i64| TimeZone::LOCAL.midnight(today.start_of_week(0).add_days(offset));
    ScheduleEvent {
        all_day: true,
        color: Some(format!("var(--color-{color}-500)")),
        resource_id: Some(row.to_string()),
        progress,
        ..ScheduleEvent::new(format!("bar-{row}"), title, day(start), day(start + days))
    }
}

/// Initiatives last for months, some already under way and others still to come.
fn initiatives(today: Date) -> Vec<ScheduleEvent> {
    vec![
        bar(today, "auth-revamp", "Auth Revamp", -30, 60, "blue", Some(100.0)),
        bar(today, "api-v2", "API v2", 20, 90, "sky", Some(30.0)),
        bar(today, "onboarding", "Onboarding Flow", -20, 60, "emerald", Some(80.0)),
        bar(today, "referrals", "Referral Program", 50, 90, "teal", Some(0.0)),
        bar(today, "tokens", "Design Tokens", -60, 70, "violet", Some(100.0)),
        bar(today, "components", "Component Library", 0, 120, "purple", Some(45.0)),
    ]
}

#[component]
pub fn CGantt3() -> impl IntoView {
    let today = use_today();
    let gantt = GanttApi::new();
    // First backlog initiative that is not on the timeline yet.
    let next = Memo::new(move |_| {
        let events = gantt.events();
        BACKLOG.iter().position(|(id, ..)| !events.iter().any(|event| event.id == format!("bar-{id}")))
    });
    let add_initiative = move |_| {
        if let Some(index) = next.get_untracked() {
            let (id, title, color) = BACKLOG[index];
            gantt.add_event(bar(today.get_untracked(), id, title, 12 + index as i64 * 20, 24, color, None));
        }
    };
    view! {
        <div class="w-full p-4">
            <Card class="w-full py-0">
                <CardContent class="p-0">
                    <Gantt
                        default_events=Signal::derive(move || initiatives(today.get()))
                        resources=roadmap()
                        default_scale=GanttScale::Quarter
                        api=gantt
                        tree_panel=GanttTreePanel { width: 200.0, ..GanttTreePanel::default() }
                        class="h-[480px] w-full"
                    >
                        <div class="flex flex-wrap items-center gap-2 border-b pe-3">
                            <GanttNav class="min-w-0 flex-1 border-b-0" />
                            <GanttToolbar>
                                <Button
                                    variant=ButtonVariant::Outline
                                    size=ButtonSize::Sm
                                    on:click=add_initiative
                                    disabled=Signal::derive(move || next.get().is_none())
                                >
                                    <Icon icon=lucide::PLUS_ICON class="size-4" />
                                    "Add to roadmap"
                                </Button>
                            </GanttToolbar>
                        </div>
                        // Workstream rows have no bar of their own: a summary spans those of their initiatives.
                        <GanttView />
                    </Gantt>
                </CardContent>
            </Card>
        </div>
    }
}
