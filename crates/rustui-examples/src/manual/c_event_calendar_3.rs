use leptos::ev::MouseEvent;
use leptos::prelude::*;
use rustui::date::{TimeZone, use_today};
use rustui::icons::lucide;
use rustui::*;

const COLORS: [(&str, &str); 5] = [
    ("var(--color-blue-500)", "Blue"),
    ("var(--color-violet-500)", "Violet"),
    ("var(--color-emerald-500)", "Emerald"),
    ("var(--color-amber-500)", "Amber"),
    ("var(--color-rose-500)", "Rose"),
];

const DURATIONS: [(&str, &str); 4] = [("30", "30 min"), ("60", "1 hour"), ("90", "1.5 hours"), ("120", "2 hours")];

/// Days count from this week's Sunday.
fn events(today: Date) -> Vec<ScheduleEvent> {
    let week = today.start_of_week(0);
    let event = |id: &str, title: &str, day: i64, hour: i64, minutes: i64, color: usize| {
        let start = TimeZone::LOCAL.midnight(week.add_days(day)).add_minutes(hour * 60);
        ScheduleEvent {
            color: Some(COLORS[color].0.to_string()),
            ..ScheduleEvent::new(id, title, start, start.add_minutes(minutes))
        }
    };
    vec![
        event("kickoff", "Project kickoff", 1, 10, 60, 0),
        event("1on1", "1:1 with Mia", 2, 14, 60, 1),
        event("review", "Design review", 4, 11, 60, 2),
        event("standup", "Team standup", 3, 9, 30, 3),
        event("interview", "Candidate interview", 5, 13, 60, 4),
        event("retro", "Sprint retro", 5, 16, 60, 1),
    ]
}

/// What the dialog edits. Without an id, it creates an event.
#[derive(Clone, PartialEq)]
struct Draft {
    id: Option<String>,
    title: String,
    date: Date,
    start_hour: i64,
    duration: i64,
    all_day: bool,
    color: String,
}

impl Draft {
    fn new(date: Date) -> Self {
        Self {
            id: None,
            title: String::new(),
            date,
            start_hour: 9,
            duration: 60,
            all_day: false,
            color: COLORS[0].0.to_string(),
        }
    }

    fn of(event: &ScheduleEvent) -> Self {
        let start = TimeZone::LOCAL.wall(event.start);
        Self {
            id: Some(event.id.clone()),
            title: event.title.clone(),
            date: start.date,
            start_hour: i64::from(start.hour()),
            duration: event.end.minutes_since(event.start).max(30),
            all_day: event.all_day,
            color: event.color.clone().unwrap_or_else(|| COLORS[0].0.to_string()),
        }
    }

    /// Writes the form into an event, new or existing.
    fn apply(&self, event: &mut ScheduleEvent) {
        let midnight = TimeZone::LOCAL.midnight(self.date);
        event.title = self.title.trim().to_string();
        event.all_day = self.all_day;
        event.color = Some(self.color.clone());
        if self.all_day {
            (event.start, event.end) = (midnight, TimeZone::LOCAL.midnight(self.date.add_days(1)));
        } else {
            event.start = midnight.add_minutes(self.start_hour * 60);
            event.end = event.start.add_minutes(self.duration);
        }
    }
}

fn hour_label(hour: i64) -> String {
    format!("{hour:02}:00")
}

#[component]
pub fn CEventCalendar3() -> impl IntoView {
    let today = use_today();
    let calendar = EventCalendarApi::new();
    let created = StoredValue::new(0);
    let open = RwSignal::new(false);
    let draft = RwSignal::new(Draft::new(today.get_untracked()));
    let edit = move |next: Draft| {
        draft.set(next);
        open.set(true);
    };
    let create_at = move |(slot, _): (ScheduleSlot, MouseEvent)| edit(Draft::new(TimeZone::LOCAL.date(slot.start)));
    let edit_event = move |(occurrence, ev): (Occurrence, MouseEvent)| {
        // The form opens instead of selecting the event.
        ev.prevent_default();
        edit(Draft::of(&occurrence.event));
    };
    let save = move || {
        let form = draft.get_untracked();
        if form.title.trim().is_empty() {
            return;
        }
        match &form.id {
            Some(id) => calendar.update_event(id, |event| form.apply(event)),
            None => {
                let id = created.get_value();
                created.set_value(id + 1);
                let start = TimeZone::LOCAL.midnight(form.date);
                let mut event = ScheduleEvent::new(format!("evt-{id}"), "", start, start);
                form.apply(&mut event);
                calendar.add_event(event);
            }
        }
        open.set(false);
    };
    let remove = move || {
        if let Some(id) = draft.get_untracked().id {
            calendar.remove_event(&id);
            open.set(false);
        }
    };
    view! {
        <div class="w-full p-4">
            <Card class="w-full py-0">
                <CardContent class="p-0">
                    <EventCalendar
                        default_events=Signal::derive(move || events(today.get()))
                        default_view=CalendarView::Month
                        api=calendar
                        on_slot_click=create_at
                        on_event_click=edit_event
                        default_interactions=ScheduleInteractions { select_slot: false, ..Default::default() }
                        class="h-[640px] w-full"
                    >
                        <div class="flex flex-wrap items-center gap-2 pe-2">
                            <EventCalendarNav class="min-w-0 flex-1" />
                            <EventCalendarToolbar>
                                <Button
                                    size=ButtonSize::Sm
                                    on:click=move |_| edit(Draft::new(today.get_untracked()))
                                >
                                    <Icon icon=lucide::PLUS_ICON class="size-4" />
                                    "Add event"
                                </Button>
                            </EventCalendarToolbar>
                        </div>
                        <EventCalendarContent />
                    </EventCalendar>
                </CardContent>
            </Card>

            <Dialog open=open on_open_change=move |next: bool| open.set(next)>
                <EventForm draft=draft on_save=move |()| save() on_remove=move |()| remove() />
            </Dialog>
        </div>
    }
}

#[component]
fn EventForm(
    draft: RwSignal<Draft>,
    #[prop(into)] on_save: Callback<()>,
    #[prop(into)] on_remove: Callback<()>,
) -> impl IntoView {
    let is_edit = Signal::derive(move || draft.get().id.is_some());
    let is_empty = Signal::derive(move || draft.get().title.trim().is_empty());
    let start = move |_: Values| hour_label(draft.get().start_hour).into_any();
    // A resized event can last any number of minutes.
    let duration = move |_: Values| {
        let minutes = draft.get().duration.to_string();
        let known = DURATIONS.iter().find(|(value, _)| *value == minutes);
        known.map_or_else(|| format!("{minutes} min"), |(_, label)| label.to_string()).into_any()
    };
    let swatch = move |(color, label): (&'static str, &'static str)| {
        let is_chosen = move || draft.get().color == color;
        view! {
            <button
                type="button"
                aria-label=label
                aria-pressed=move || is_chosen().to_string()
                on:click=move |_| draft.update(|draft| draft.color = color.to_string())
                style=format!("background-color:{color}")
                class=move || {
                    cn!(
                        "ring-offset-background size-6 rounded-full transition",
                        if is_chosen() { "ring-ring ring-2 ring-offset-2" } else { "" }
                    )
                }
            ></button>
        }
    };
    view! {
        <DialogContent class="sm:max-w-sm">
            <DialogHeader>
                <DialogTitle>{move || if is_edit.get() { "Edit event" } else { "New event" }}</DialogTitle>
                <DialogDescription>{move || draft.get().date.format("EEEE, MMMM d, yyyy")}</DialogDescription>
            </DialogHeader>

            <FieldGroup>
                <Field>
                    <FieldLabel html_for="ec-crud-title">"Title"</FieldLabel>
                    <Input
                        attr:id="ec-crud-title"
                        attr:placeholder="Add a title"
                        attr:value=move || draft.get().title
                        prop:value=move || draft.get().title
                        on:input=move |ev| {
                            let title = event_target_value(&ev);
                            draft.update(|draft| draft.title = title);
                        }
                    />
                </Field>

                <Field>
                    <FieldLabel>"Color"</FieldLabel>
                    <div class="flex gap-2">{COLORS.map(swatch).collect_view()}</div>
                </Field>

                <Show when=move || !draft.get().all_day>
                    <div class="grid grid-cols-2 gap-3">
                        <Field>
                            <FieldLabel html_for="ec-crud-start">"Start"</FieldLabel>
                            <Select
                                value=Signal::derive(move || draft.get().start_hour.to_string())
                                on_value_change=move |value: String| {
                                    let hour = value.parse().unwrap_or(9);
                                    draft.update(|draft| draft.start_hour = hour);
                                }
                            >
                                <SelectTrigger id="ec-crud-start" size=SelectSize::Sm>
                                    <SelectValue view=start />
                                </SelectTrigger>
                                <SelectContent>
                                    {(7..=19)
                                        .map(|hour: i64| {
                                            view! { <SelectItem value=hour.to_string()>{hour_label(hour)}</SelectItem> }
                                        })
                                        .collect_view()}
                                </SelectContent>
                            </Select>
                        </Field>
                        <Field>
                            <FieldLabel html_for="ec-crud-duration">"Duration"</FieldLabel>
                            <Select
                                value=Signal::derive(move || draft.get().duration.to_string())
                                on_value_change=move |value: String| {
                                    let minutes = value.parse().unwrap_or(60);
                                    draft.update(|draft| draft.duration = minutes);
                                }
                            >
                                <SelectTrigger id="ec-crud-duration" size=SelectSize::Sm>
                                    <SelectValue view=duration />
                                </SelectTrigger>
                                <SelectContent>
                                    {DURATIONS
                                        .map(|(value, label)| view! { <SelectItem value=value>{label}</SelectItem> })
                                        .collect_view()}
                                </SelectContent>
                            </Select>
                        </Field>
                    </div>
                </Show>

                <Field orientation=FieldOrientation::Horizontal>
                    <FieldLabel html_for="ec-crud-allday" class="font-normal">
                        "All day"
                    </FieldLabel>
                    <Switch
                        id="ec-crud-allday"
                        checked=Signal::derive(move || draft.get().all_day)
                        on_checked_change=move |all_day| draft.update(|draft| draft.all_day = all_day)
                    />
                </Field>
            </FieldGroup>

            <DialogFooter class="sm:justify-between">
                <Show when=move || is_edit.get() fallback=|| view! { <span></span> }>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        class="text-destructive hover:text-destructive"
                        on:click=move |_| on_remove.run(())
                    >
                        "Delete"
                    </Button>
                </Show>
                <div class="flex gap-2">
                    <DialogClose render=button_as(ButtonVariant::Outline, ButtonSize::Sm)>"Cancel"</DialogClose>
                    <Button
                        size=ButtonSize::Sm
                        on:click=move |_| on_save.run(())
                        disabled=Signal::derive(move || is_empty.get())
                    >
                        {move || if is_edit.get() { "Save changes" } else { "Create event" }}
                    </Button>
                </div>
            </DialogFooter>
        </DialogContent>
    }
}
