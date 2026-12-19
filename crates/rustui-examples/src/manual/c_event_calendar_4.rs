use leptos::prelude::*;
use rustui::date::{TimeZone, use_today};
use rustui::icons::{IconData, lucide};
use rustui::*;

/// One source for the color of the bars, the icon and the legend.
#[derive(Clone, Copy)]
enum Track {
    Design,
    Engineering,
    Marketing,
    Product,
}

impl Track {
    const ALL: [Self; 4] = [Self::Design, Self::Engineering, Self::Marketing, Self::Product];

    const fn label(self) -> &'static str {
        match self {
            Self::Design => "Design",
            Self::Engineering => "Engineering",
            Self::Marketing => "Marketing",
            Self::Product => "Product",
        }
    }

    const fn color(self) -> &'static str {
        match self {
            Self::Design => "var(--color-violet-500)",
            Self::Engineering => "var(--color-sky-500)",
            Self::Marketing => "var(--color-orange-500)",
            Self::Product => "var(--color-teal-500)",
        }
    }

    const fn icon(self) -> IconData {
        match self {
            Self::Design => lucide::PALETTE_ICON,
            Self::Engineering => lucide::CODE_ICON,
            Self::Marketing => lucide::MEGAPHONE_ICON,
            Self::Product => lucide::COMPASS_ICON,
        }
    }
}

/// Whole days, from the first one up to the one after the last.
fn project(id: &str, title: &str, start: Date, days: i64, track: Track) -> ScheduleEvent {
    let at = |offset: i64| TimeZone::LOCAL.midnight(start.add_days(offset));
    ScheduleEvent {
        all_day: true,
        color: Some(track.color().to_string()),
        data: Some(ScheduleData::new(track)),
        ..ScheduleEvent::new(id, title, at(0), at(days))
    }
}

/// A month of work. Days count from this week's Monday.
fn projects(today: Date) -> Vec<ScheduleEvent> {
    let week = today.start_of_week(1);
    let span = |id, title, start: i64, end: i64, track| project(id, title, week.add_days(start), end - start, track);
    vec![
        span("onboarding", "Onboarding revamp", -2, 1, Track::Product),
        span("design-sprint", "Design sprint", 1, 4, Track::Design),
        span("api-migration", "API migration", 2, 6, Track::Engineering),
        span("user-research", "User research", 3, 5, Track::Product),
        span("brand-refresh", "Brand refresh", 8, 10, Track::Design),
        span("launch", "Launch campaign", 9, 13, Track::Marketing),
        span("roadmap", "Roadmap review", 15, 16, Track::Engineering),
    ]
}

/// Title and track of an event.
fn facts(state: EventCalendarEventState) -> Option<(String, Track)> {
    let event = state.segment.get().occurrence.event;
    let track = *event.data.as_ref()?.get::<Track>()?;
    Some((event.title.clone(), track))
}

fn chip(state: EventCalendarEventState) -> Option<AnyView> {
    let (title, track) = facts(state)?;
    let content = view! {
        <span class="flex w-full min-w-0 items-center gap-1.5">
            <span class="flex shrink-0 text-(--ec-event-color)">
                <Icon icon=track.icon() class="size-3.5" />
            </span>
            <span class="truncate font-medium">{title}</span>
        </span>
    };
    Some(content.into_any())
}

fn tooltip(state: EventCalendarEventState) -> Option<AnyView> {
    let (title, track) = facts(state)?;
    let content = view! {
        <div class="space-y-0.5">
            <p class="font-medium">{title}</p>
            <p class="text-muted-foreground text-xs">{track.label()}</p>
        </div>
    };
    Some(content.into_any())
}

#[component]
pub fn CEventCalendar4() -> impl IntoView {
    let today = use_today();
    let calendar = EventCalendarApi::new();
    let added = StoredValue::new(0);
    let add = move |id: &str, title: &str, days: i64, track: Track| {
        let count = added.get_value();
        added.set_value(count + 1);
        let event = project(&format!("{id}-{count}"), title, today.get_untracked(), days, track);
        let start = event.start;
        calendar.add_event(event);
        calendar.go_to(start);
    };
    let legend = |track: Track| {
        view! {
            <span class="flex items-center gap-1.5">
                <span
                    aria-hidden="true"
                    class="size-2 rounded-full"
                    style=format!("background-color:{}", track.color())
                ></span>
                {track.label()}
            </span>
        }
    };
    view! {
        <div class="w-full p-4">
            <Card class="w-full py-0">
                <CardContent class="p-0">
                    <EventCalendar
                        default_events=Signal::derive(move || projects(today.get()))
                        default_view=CalendarView::Month
                        week_starts_on=1
                        api=calendar
                        render_event=chip
                        render_event_tooltip=tooltip
                        event_tooltip=EventCalendarTooltip::default()
                        // Projects move and stretch, but a stray drag must not create one.
                        default_interactions=ScheduleInteractions { select_slot: false, ..Default::default() }
                        class="h-[640px] w-full"
                    >
                        <div class="flex flex-wrap items-center gap-2 pe-2">
                            <EventCalendarNav class="min-w-0 flex-1" view_switcher=false />
                            <EventCalendarToolbar>
                                <Button
                                    variant=ButtonVariant::Outline
                                    size=ButtonSize::Sm
                                    on:click=move |_| add("milestone", "Milestone", 1, Track::Product)
                                >
                                    <Icon icon=lucide::FLAG_ICON class="size-4" />
                                    "Milestone"
                                </Button>
                                <Button
                                    size=ButtonSize::Sm
                                    on:click=move |_| add("project", "New project", 3, Track::Design)
                                >
                                    <Icon icon=lucide::PLUS_ICON class="size-4" />
                                    "New project"
                                </Button>
                            </EventCalendarToolbar>
                        </div>
                        <EventCalendarContent />
                    </EventCalendar>
                    <div class="text-muted-foreground flex flex-wrap items-center gap-x-4 gap-y-2 border-t px-4 py-3 text-xs">
                        {Track::ALL.map(legend).collect_view()}
                    </div>
                </CardContent>
            </Card>
        </div>
    }
}
