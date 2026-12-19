use leptos::prelude::*;
use rustui::date::{TimeZone, use_today};
use rustui::icons::lucide;
use rustui::*;

/// Client of an appointment.
#[derive(Clone)]
struct Client {
    name: &'static str,
    initials: &'static str,
    portrait: Option<&'static str>,
    service: Option<&'static str>,
}

const NEW_CLIENT: Client = Client { name: "New appointment", initials: "+", portrait: None, service: None };

/// A consultant's day, with gaps left open to book.
fn appointments(today: Date) -> Vec<ScheduleEvent> {
    let appointment = |id: &str, hour: i64, minutes: i64, color: &str, client: Client| {
        let start = TimeZone::LOCAL.midnight(today).add_minutes(hour * 60);
        ScheduleEvent {
            color: Some(format!("var(--color-{color}-500)")),
            data: Some(ScheduleData::new(client.clone())),
            ..ScheduleEvent::new(id, client.name, start, start.add_minutes(minutes))
        }
    };
    let client =
        |name, initials, portrait, service| Client { name, initials, portrait: Some(portrait), service: Some(service) };
    vec![
        appointment("a1", 9, 45, "violet", client("Dana Whitfield", "DW", "women/44", "Consultation")),
        appointment("a2", 11, 45, "sky", client("Marco Reyes", "MR", "men/32", "Follow-up")),
        appointment("a3", 14, 60, "amber", client("Priya Nair", "PN", "women/68", "Assessment")),
        appointment("a4", 16, 45, "rose", client("Leon Fischer", "LF", "men/75", "Therapy")),
    ]
}

/// The client, and the service when the block is tall enough for a second line.
fn chip(state: EventCalendarEventState) -> Option<AnyView> {
    let segment = state.segment.get();
    let client = segment.occurrence.event.data.as_ref()?.get::<Client>()?.clone();
    let minutes = segment.minutes.map_or(0, |(start, end)| end - start);
    // Created inside `Avatar`, so that the initials give way once the image has loaded.
    let portrait = move || {
        client.portrait.map(|portrait| {
            let src = format!("https://randomuser.me/api/portraits/{portrait}.jpg");
            view! { <AvatarImage src=src alt=client.name /> }
        })
    };
    let service = client.service.filter(|_| minutes >= 45).map(|service| {
        let class = "truncate ps-[1.625rem] text-[11px] font-medium text-(--ec-event-color)";
        view! { <span class=class>{service}</span> }
    });
    let content = view! {
        <span class="flex h-full w-full min-w-0 flex-col justify-start gap-0.5">
            <span class="flex min-w-0 items-center gap-1.5">
                <Avatar class="size-5 shrink-0">
                    {portrait}
                    <AvatarFallback class="bg-(--ec-event-color)/25 text-[9px] font-semibold text-(--ec-event-color)">
                        {client.initials}
                    </AvatarFallback>
                </Avatar>
                <span class="truncate font-medium">{client.name}</span>
            </span>
            {service}
        </span>
    };
    Some(content.into_any())
}

#[component]
pub fn CEventCalendar5() -> impl IntoView {
    let today = use_today();
    let calendar = EventCalendarApi::new();
    let booked = StoredValue::new(0);
    let is_free = move |start: Moment, end: Moment| calendar.overlapping(MomentRange::new(start, end), None).is_empty();
    let book = move |start: Moment, end: Moment| {
        let id = booked.get_value();
        booked.set_value(id + 1);
        calendar.add_event(ScheduleEvent {
            color: Some("var(--color-emerald-500)".to_string()),
            data: Some(ScheduleData::new(NEW_CLIENT)),
            ..ScheduleEvent::new(format!("appt-{id}"), NEW_CLIENT.name, start, end)
        });
    };
    let book_slot = move |slot: ScheduleSlot| book(slot.start, slot.end);
    let can_book = move |slot: ScheduleSlot| is_free(slot.start, slot.end);
    // First free 45 minutes between 9:00 and 18:00.
    let add_appointment = move |_| {
        let midnight = TimeZone::LOCAL.midnight(today.get_untracked());
        let starts = (9 * 60..=18 * 60 - 45).step_by(30).map(|minutes| midnight.add_minutes(minutes));
        let free = untrack(|| starts.into_iter().find(|start| is_free(*start, start.add_minutes(45))));
        if let Some(start) = free {
            book(start, start.add_minutes(45));
            calendar.go_to(start);
        }
    };
    view! {
        <div class="w-full p-4">
            <Card class="w-full py-0">
                <CardContent class="p-0">
                    <EventCalendar
                        default_events=Signal::derive(move || appointments(today.get()))
                        default_view=CalendarView::Day
                        day_start_hour=9
                        day_end_hour=18
                        interval=30
                        snap_duration=15
                        api=calendar
                        render_event=chip
                        // The calendar only reports the drawn slot: the appointment is created here.
                        on_select_slot=book_slot
                        can_select_slot=can_book
                        class="h-[600px] w-full"
                    >
                        <div class="flex flex-wrap items-center gap-2 pe-2">
                            <EventCalendarNav class="min-w-0 flex-1" />
                            <EventCalendarToolbar>
                                <Button
                                    variant=ButtonVariant::Outline
                                    size=ButtonSize::Sm
                                    on:click=move |_| calendar.set_view(CalendarView::Agenda)
                                >
                                    <Icon icon=lucide::LIST_ICON class="size-4" />
                                    "Agenda"
                                </Button>
                                <Button size=ButtonSize::Sm on:click=add_appointment>
                                    <Icon icon=lucide::PLUS_ICON class="size-4" />
                                    "New appointment"
                                </Button>
                            </EventCalendarToolbar>
                        </div>
                        <EventCalendarContent />
                    </EventCalendar>
                    <p class="text-muted-foreground border-t px-4 py-3 text-xs">
                        "Drag across an open time to book an appointment. Slots that overlap an existing booking are blocked."
                    </p>
                </CardContent>
            </Card>
        </div>
    }
}
