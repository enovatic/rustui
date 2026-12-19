use leptos::prelude::*;
use rustui::date::{TimeZone, use_today};
use rustui::icons::lucide;
use rustui::*;

/// Each room is a column of the resource view.
fn rooms() -> Vec<EventCalendarResource> {
    vec![
        EventCalendarResource::new("r101", "101 · King").color("var(--color-blue-500)"),
        EventCalendarResource::new("r102", "102 · Queen").color("var(--color-emerald-500)"),
        EventCalendarResource::new("r204", "204 · Twin").color("var(--color-violet-500)"),
        EventCalendarResource::new("r301", "Suite 301").color("var(--color-amber-500)"),
    ]
}

/// One source for the color of the blocks and for the legend.
#[derive(Clone, Copy)]
enum Status {
    Occupied,
    CheckOut,
    Housekeeping,
    CheckIn,
}

impl Status {
    const ALL: [Self; 4] = [Self::Occupied, Self::CheckOut, Self::Housekeeping, Self::CheckIn];

    const fn label(self) -> &'static str {
        match self {
            Self::Occupied => "Occupied",
            Self::CheckOut => "Check-out",
            Self::Housekeeping => "Housekeeping",
            Self::CheckIn => "Check-in",
        }
    }

    const fn color(self) -> &'static str {
        match self {
            Self::Occupied => "var(--color-emerald-500)",
            Self::CheckOut => "var(--color-rose-500)",
            Self::Housekeeping => "var(--color-cyan-500)",
            Self::CheckIn => "var(--color-blue-500)",
        }
    }
}

/// Hours are fractional: 11.5 is 11:30.
fn booking(day: Date, id: &str, title: &str, (start, end): (f64, f64), room: &str, status: Status) -> ScheduleEvent {
    let at = |hour: f64| TimeZone::LOCAL.midnight(day).add_minutes((hour * 60.0).round() as i64);
    ScheduleEvent {
        resource_id: Some(room.to_string()),
        color: Some(status.color().to_string()),
        ..ScheduleEvent::new(id, title, at(start), at(end))
    }
}

/// A hotel's day: stays, turnovers, housekeeping and check-ins.
fn bookings(today: Date) -> Vec<ScheduleEvent> {
    use Status::{CheckIn, CheckOut, Housekeeping, Occupied};
    [
        ("stay-reed", "Occupied · Reed", (8.0, 10.0), "r101", Occupied),
        ("checkout-reed", "Check-out · Reed", (10.0, 10.5), "r101", CheckOut),
        ("clean-101", "Housekeeping", (10.5, 12.0), "r101", Housekeeping),
        ("checkin-alvarez", "Check-in · Alvarez", (14.0, 15.0), "r101", CheckIn),
        ("stay-chen", "Occupied · Chen", (8.0, 16.0), "r102", Occupied),
        ("checkout-chen", "Check-out · Chen", (16.0, 16.5), "r102", CheckOut),
        ("clean-102", "Housekeeping", (16.5, 18.0), "r102", Housekeeping),
        ("checkout-novak", "Check-out · Novak", (11.0, 11.5), "r204", CheckOut),
        ("clean-204", "Deep clean", (11.5, 13.0), "r204", Housekeeping),
        ("checkin-ford", "Check-in · Ford", (15.0, 16.0), "r204", CheckIn),
        ("stay-ford", "Occupied · Ford", (16.0, 20.0), "r204", Occupied),
        ("clean-301", "Housekeeping", (8.0, 9.5), "r301", Housekeeping),
        ("checkin-osei", "Check-in · Osei", (10.0, 11.0), "r301", CheckIn),
        ("stay-osei", "Occupied · Osei", (11.0, 20.0), "r301", Occupied),
    ]
    .into_iter()
    .map(|(id, title, hours, room, status)| booking(today, id, title, hours, room, status))
    .collect()
}

#[component]
pub fn CEventCalendar2() -> impl IntoView {
    let today = use_today();
    let calendar = EventCalendarApi::new();
    let added = StoredValue::new(0);

    // An hour at noon in the first room. A real app would open a form.
    let add_booking = move |_| {
        let id = added.get_value();
        added.set_value(id + 1);
        let id = format!("booking-{id}");
        let event = booking(today.get_untracked(), &id, "New booking", (12.0, 13.0), "r101", Status::CheckIn);
        let start = event.start;
        calendar.add_event(event);
        calendar.go_to(start);
    };
    let legend = |status: Status| {
        view! {
            <span class="flex items-center gap-1.5">
                <span
                    aria-hidden="true"
                    class="size-2 rounded-full"
                    style=format!("background-color:{}", status.color())
                ></span>
                {status.label()}
            </span>
        }
    };
    view! {
        <div class="w-full p-4">
            <Card class="w-full py-0">
                <CardContent class="p-0">
                    <EventCalendar
                        default_events=Signal::derive(move || bookings(today.get()))
                        default_view=CalendarView::Resource
                        resources=rooms()
                        day_start_hour=8
                        day_end_hour=20
                        interval=60
                        // A stray drag must not carve out a booking: creation goes through the button.
                        default_interactions=ScheduleInteractions { select_slot: false, ..Default::default() }
                        api=calendar
                        class="h-[600px] w-full"
                    >
                        <div class="flex flex-wrap items-center gap-2 pe-2">
                            <EventCalendarNav class="min-w-0 flex-1" view_switcher=false />
                            <EventCalendarToolbar>
                                <Button size=ButtonSize::Sm on:click=add_booking>
                                    <Icon icon=lucide::PLUS_ICON class="size-4" />
                                    "New booking"
                                </Button>
                            </EventCalendarToolbar>
                        </div>
                        <EventCalendarContent />
                    </EventCalendar>
                    <div class="text-muted-foreground flex flex-wrap items-center gap-x-4 gap-y-2 border-t px-4 py-3 text-xs">
                        {Status::ALL.map(legend).collect_view()}
                    </div>
                </CardContent>
            </Card>
        </div>
    }
}
