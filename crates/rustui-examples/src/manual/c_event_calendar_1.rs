use leptos::prelude::*;
use rustui::date::{DateLocale, TimeZone, locale, use_today};
use rustui::icons::lucide;
use rustui::*;

// ------------------------------------------------------------------ data

/// Resources unlock the resource day view, so the view switcher offers every view.
fn team() -> Vec<EventCalendarResource> {
    vec![
        EventCalendarResource::new("alex", "Alex").color("var(--color-blue-500)"),
        EventCalendarResource::new("mia", "Mia").color("var(--color-violet-500)"),
        EventCalendarResource::new("sam", "Sam").color("var(--color-emerald-500)"),
    ]
}

/// A balanced current week, plus a light scatter in the nearby weeks. Days count from this week's Sunday.
fn events(today: Date) -> Vec<ScheduleEvent> {
    let week = today.start_of_week(0);
    let day = |offset: i64| TimeZone::LOCAL.midnight(week.add_days(offset));
    let timed = |id: &str, title: &str, on: i64, start: f64, hours: f64, who: &str, color: Option<&str>| {
        let at = |hour: f64| day(on).add_minutes((hour * 60.0) as i64);
        ScheduleEvent {
            color: color.map(|color| format!("var(--color-{color}-500)")),
            resource_id: Some(who.to_string()),
            ..ScheduleEvent::new(id, title, at(start), at(start + hours))
        }
    };
    vec![
        timed("team-sync", "Team sync", 1, 9.0, 0.5, "alex", None),
        timed("design-review", "Design review", 2, 11.0, 1.0, "mia", Some("violet")),
        timed("product-demo", "Product demo", 3, 15.0, 1.0, "sam", Some("emerald")),
        timed("roadmap-planning", "Roadmap planning", 4, 10.0, 1.5, "alex", Some("indigo")),
        timed("client-call", "Client call", 5, 14.0, 1.0, "mia", Some("amber")),
        ScheduleEvent {
            all_day: true,
            color: Some("var(--color-rose-500)".to_string()),
            ..ScheduleEvent::new("team-offsite", "Team offsite", day(4), day(6))
        },
        timed("sprint-planning", "Sprint planning", 9, 9.5, 1.0, "sam", Some("blue")),
        timed("quarterly-review", "Quarterly review", 17, 13.0, 1.5, "alex", Some("cyan")),
    ]
}

/// Custom content for two events. `None` keeps the built-in dot, title and time for the others.
fn event_content(state: EventCalendarEventState) -> Option<AnyView> {
    let event = state.segment.get().occurrence.event;
    let title = event.title.clone();
    match event.id.as_str() {
        "design-review" => {
            let attendee = |initials: &'static str, color: &'static str| {
                view! {
                    <Avatar class="ring-background size-4 ring-1">
                        <AvatarFallback class=format!(
                            "{color} text-[8px] font-semibold text-white",
                        )>{initials}</AvatarFallback>
                    </Avatar>
                }
            };
            let content = view! {
                <span class="flex shrink-0 -space-x-1">
                    {attendee("MJ", "bg-violet-500")} {attendee("AL", "bg-sky-500")}
                </span>
                <span class="truncate font-medium">{title}</span>
            };
            Some(content.into_any())
        }
        // One row for the dot, the title and the pill: a tall block of the time grid stacks its children.
        "client-call" => {
            let content = view! {
                <span class="flex w-full min-w-0 items-center gap-1.5">
                    <span
                        aria-hidden="true"
                        class="-me-0.5 size-1.5 shrink-0 rounded-full bg-(--ec-event-color)"
                    ></span>
                    <span class="truncate font-medium">{title}</span>
                    <span class="ms-auto shrink-0 rounded bg-(--ec-event-color)/25 px-1 text-[10px] font-semibold">
                        "30m"
                    </span>
                </span>
            };
            Some(content.into_any())
        }
        _ => None,
    }
}

// ------------------------------------------------------------------ languages and time zones

const LANGUAGES: [(&str, &str); 6] =
    [("en", "English"), ("de", "Deutsch"), ("fr", "Français"), ("es", "Español"), ("ja", "日本語"), ("ar", "العربية")];

/// Dates of the language, and the labels it doesn't cover.
fn language(id: &str) -> (&'static DateLocale, EventCalendarLabels) {
    let labels = |[today, all_day, no_events]: [&'static str; 3],
                  more: fn(usize) -> String,
                  days: fn(i64) -> String,
                  [month, week, day, agenda, resource]: [&'static str; 5]| EventCalendarLabels {
        today,
        all_day,
        no_events,
        more,
        days,
        views: [month, week, day, "", agenda, resource],
        ..EventCalendarLabels::default()
    };
    match id {
        "de" => (
            &locale::DE,
            labels(
                ["Heute", "Ganztägig", "Keine Termine"],
                |count| format!("+{count} weitere"),
                |count| format!("{count} Tage"),
                ["Monat", "Woche", "Tag", "Agenda", "Zeitraster"],
            ),
        ),
        "fr" => (
            &locale::FR,
            labels(
                ["Aujourd'hui", "Journée entière", "Aucun événement"],
                |count| format!("+{count} autres"),
                |count| format!("{count} jours"),
                ["Mois", "Semaine", "Jour", "Agenda", "Grille horaire"],
            ),
        ),
        "es" => (
            &locale::ES,
            labels(
                ["Hoy", "Todo el día", "Sin eventos"],
                |count| format!("+{count} más"),
                |count| format!("{count} días"),
                ["Mes", "Semana", "Día", "Agenda", "Cuadrícula"],
            ),
        ),
        "ja" => (
            &locale::JA,
            labels(
                ["今日", "終日", "予定なし"],
                |count| format!("他{count}件"),
                |count| format!("{count}日間"),
                ["月", "週", "日", "予定", "タイムグリッド"],
            ),
        ),
        "ar" => (
            &locale::AR,
            labels(
                ["اليوم", "طوال اليوم", "لا توجد أحداث"],
                |count| format!("+{count} المزيد"),
                |count| format!("{count} أيام"),
                ["شهر", "أسبوع", "يوم", "جدول الأعمال", "شبكة زمنية"],
            ),
        ),
        _ => (&locale::EN_US, EventCalendarLabels::default()),
    }
}

/// Each option gives its id, its label and the name of its zone.
const TIME_ZONES: [(&str, &str, Option<&str>); 5] = [
    ("local", "Browser", None),
    ("ny", "New York", Some("America/New_York")),
    ("london", "London", Some("Europe/London")),
    ("tokyo", "Tokyo", Some("Asia/Tokyo")),
    ("kolkata", "Kolkata", Some("Asia/Kolkata")),
];

fn time_zone(id: &str) -> TimeZone {
    let name = TIME_ZONES.iter().find(|(zone, ..)| *zone == id).and_then(|(.., name)| *name);
    name.and_then(TimeZone::named).unwrap_or(TimeZone::LOCAL)
}

// ------------------------------------------------------------------ settings

#[derive(Clone, PartialEq)]
struct Settings {
    weekends: bool,
    week_numbers: bool,
    now_indicator: bool,
    off_days: bool,
    interactions: ScheduleInteractions,
    week_start: String,
    day_start: String,
    day_end: String,
    interval: String,
    snap: String,
    event_tooltip: bool,
    day_add_button: bool,
    language: String,
    time_zone: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            weekends: true,
            week_numbers: false,
            now_indicator: true,
            off_days: false,
            interactions: ScheduleInteractions::default(),
            week_start: "0".to_string(),
            day_start: "0".to_string(),
            day_end: "24".to_string(),
            interval: "60".to_string(),
            snap: "15".to_string(),
            event_tooltip: false,
            day_add_button: false,
            language: "en".to_string(),
            time_zone: "local".to_string(),
        }
    }
}

/// Points to one setting, to read it or to change it.
type Setting<T> = fn(&mut Settings) -> &mut T;

#[component]
fn SettingSwitch(
    settings: RwSignal<Settings>,
    id: &'static str,
    label: &'static str,
    field: Setting<bool>,
) -> impl IntoView {
    view! {
        <div class="flex items-center justify-between gap-4">
            <Label html_for=id class="font-normal">
                {label}
            </Label>
            <Switch
                id=id
                checked=Signal::derive(move || *field(&mut settings.get()))
                on_checked_change=move |checked| settings.update(|settings| *field(settings) = checked)
            />
        </div>
    }
}

#[component]
fn SettingSelect(
    settings: RwSignal<Settings>,
    id: &'static str,
    label: &'static str,
    #[prop(default = "w-28")] width: &'static str,
    options: Vec<(&'static str, &'static str)>,
    field: Setting<String>,
) -> impl IntoView {
    let choices = options.clone();
    let item = |(value, label): (&'static str, &'static str)| view! { <SelectItem value=value>{label}</SelectItem> };
    view! {
        <div class="flex items-center justify-between gap-4">
            <Label html_for=id class="font-normal">
                {label}
            </Label>
            // `items` gives the label to show for the current value.
            <Select
                items=options
                value=Signal::derive(move || field(&mut settings.get()).clone())
                on_value_change=move |value| settings.update(|settings| *field(settings) = value)
            >
                <SelectTrigger id=id size=SelectSize::Sm class=width>
                    <SelectValue />
                </SelectTrigger>
                <SelectContent>{choices.iter().copied().map(item).collect_view()}</SelectContent>
            </Select>
        </div>
    }
}

/// `has_hours` tells whether the current view renders an hour track, the only place where its settings show.
#[component]
fn SettingsMenu(settings: RwSignal<Settings>, has_hours: Memo<bool>) -> impl IntoView {
    let zones = || TIME_ZONES.iter().map(|(id, label, _)| (*id, *label)).collect::<Vec<_>>();
    view! {
        <Popover>
            <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Sm)>
                <Icon icon=lucide::SETTINGS2_ICON class="size-4" />
                "Settings"
            </PopoverTrigger>
            <PopoverContent align=Align::End side_offset=8.0 class="w-80">
                <Tabs default_value="view">
                    <TabsList class="w-full">
                        <TabsTrigger value="view" class="flex-1">
                            "View"
                        </TabsTrigger>
                        <Show when=move || has_hours.get()>
                            <TabsTrigger value="time" class="flex-1">
                                "Time grid"
                            </TabsTrigger>
                        </Show>
                        <TabsTrigger value="behavior" class="flex-1">
                            "Behavior"
                        </TabsTrigger>
                        <TabsTrigger value="region" class="flex-1">
                            "Region"
                        </TabsTrigger>
                    </TabsList>
                    <TabsContent value="view" class="flex flex-col gap-3">
                        <SettingSwitch
                            settings=settings
                            id="ec-set-weekends"
                            label="Weekends"
                            field=|settings| &mut settings.weekends
                        />
                        <SettingSwitch
                            settings=settings
                            id="ec-set-week-numbers"
                            label="Week numbers"
                            field=|settings| &mut settings.week_numbers
                        />
                        <SettingSwitch
                            settings=settings
                            id="ec-set-now"
                            label="Now indicator"
                            field=|settings| &mut settings.now_indicator
                        />
                        <SettingSwitch
                            settings=settings
                            id="ec-set-off-days"
                            label="Mark off days"
                            field=|settings| &mut settings.off_days
                        />
                        <SettingSwitch
                            settings=settings
                            id="ec-set-day-add"
                            label="Day add button"
                            field=|settings| &mut settings.day_add_button
                        />
                        <SettingSelect
                            settings=settings
                            id="ec-set-week-start"
                            label="Week starts"
                            options=vec![("0", "Sunday"), ("1", "Monday")]
                            field=|settings| &mut settings.week_start
                        />
                    </TabsContent>
                    <TabsContent value="time" class="flex flex-col gap-3">
                        <SettingSelect
                            settings=settings
                            id="ec-set-day-start"
                            label="Day starts"
                            options=vec![("0", "00:00"), ("6", "06:00"), ("8", "08:00")]
                            field=|settings| &mut settings.day_start
                        />
                        <SettingSelect
                            settings=settings
                            id="ec-set-day-end"
                            label="Day ends"
                            options=vec![("18", "18:00"), ("20", "20:00"), ("24", "24:00")]
                            field=|settings| &mut settings.day_end
                        />
                        <SettingSelect
                            settings=settings
                            id="ec-set-interval"
                            label="Grid interval"
                            options=vec![("30", "30 min"), ("60", "60 min")]
                            field=|settings| &mut settings.interval
                        />
                        <SettingSelect
                            settings=settings
                            id="ec-set-snap"
                            label="Drag snap"
                            options=vec![("5", "5 min"), ("15", "15 min"), ("30", "30 min")]
                            field=|settings| &mut settings.snap
                        />
                    </TabsContent>
                    <TabsContent value="behavior" class="flex flex-col gap-3">
                        <SettingSwitch
                            settings=settings
                            id="ec-set-drag"
                            label="Drag to move"
                            field=|settings| &mut settings.interactions.drag
                        />
                        <SettingSwitch
                            settings=settings
                            id="ec-set-resize"
                            label="Drag to resize"
                            field=|settings| &mut settings.interactions.resize
                        />
                        <SettingSwitch
                            settings=settings
                            id="ec-set-select-slot"
                            label="Drag to create"
                            field=|settings| &mut settings.interactions.select_slot
                        />
                        <SettingSwitch
                            settings=settings
                            id="ec-set-tooltip"
                            label="Event tooltips"
                            field=|settings| &mut settings.event_tooltip
                        />
                    </TabsContent>
                    <TabsContent value="region" class="flex flex-col gap-3">
                        <SettingSelect
                            settings=settings
                            id="ec-set-language"
                            label="Language"
                            width="w-36"
                            options=LANGUAGES.to_vec()
                            field=|settings| &mut settings.language
                        />
                        <SettingSelect
                            settings=settings
                            id="ec-set-timezone"
                            label="Time zone"
                            width="w-36"
                            options=zones()
                            field=|settings| &mut settings.time_zone
                        />
                        <p class="text-muted-foreground text-xs leading-relaxed">
                            "Language switches the date-fns locale and every UI label. Time zone shifts all event times. Arabic also flips the calendar to right-to-left."
                        </p>
                    </TabsContent>
                </Tabs>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    class="mt-4 w-full"
                    on:click=move |_| settings.set(Settings::default())
                >
                    "Reset to defaults"
                </Button>
            </PopoverContent>
        </Popover>
    }
}

// ------------------------------------------------------------------ calendar

#[component]
pub fn CEventCalendar1() -> impl IntoView {
    let today = use_today();
    let calendar = EventCalendarApi::new();
    let settings = RwSignal::new(Settings::default());
    let view = RwSignal::new(CalendarView::Month);
    let added = StoredValue::new(0);
    let words = Signal::derive(move || language(&settings.get().language));
    let number = move |field: Setting<String>| {
        Signal::derive(move || field(&mut settings.get()).parse::<i64>().unwrap_or_default())
    };
    let view_settings = move || {
        let settings = settings.get();
        EventCalendarViewSettings {
            weekends: Some(settings.weekends),
            week_numbers: Some(settings.week_numbers),
            now_indicator: Some(settings.now_indicator),
            off_days: Some(settings.off_days),
        }
    };

    // An hour at noon today. A real app would open a form.
    let add_event = move |_| {
        let start = TimeZone::LOCAL.midnight(today.get_untracked()).add_minutes(12 * 60);
        let id = added.get_value();
        added.set_value(id + 1);
        calendar.add_event(ScheduleEvent {
            resource_id: Some("alex".to_string()),
            color: Some("var(--color-blue-500)".to_string()),
            ..ScheduleEvent::new(format!("new-event-{id}"), "New event", start, start.add_minutes(60))
        });
        calendar.go_to(start);
    };
    view! {
        <div class="w-full p-4" dir=move || if settings.get().language == "ar" { "rtl" } else { "ltr" }>
            <Card class="w-full py-0">
                <CardContent class="p-0">
                    <EventCalendar
                        default_events=Signal::derive(move || events(today.get()))
                        default_view=CalendarView::Month
                        on_view_change=move |next| view.set(next)
                        resources=team()
                        api=calendar
                        render_event=event_content
                        locale=Signal::derive(move || words.get().0)
                        labels=Signal::derive(move || words.get().1)
                        time_zone=Signal::derive(move || time_zone(&settings.get().time_zone))
                        view_settings=Signal::derive(move || Some(view_settings()))
                        interactions=Signal::derive(move || Some(settings.get().interactions))
                        on_interactions_change=move |interactions| {
                            settings.update(|settings| settings.interactions = interactions)
                        }
                        week_starts_on=Signal::derive(move || settings.get().week_start.parse::<u32>().ok())
                        day_start_hour=number(|settings| &mut settings.day_start)
                        day_end_hour=number(|settings| &mut settings.day_end)
                        interval=number(|settings| &mut settings.interval)
                        snap_duration=number(|settings| &mut settings.snap)
                        event_tooltip=Signal::derive(move || {
                            settings.get().event_tooltip.then(EventCalendarTooltip::default)
                        })
                        day_add_button=Signal::derive(move || settings.get().day_add_button)
                        off_days=OffDays::from(true)
                        class="h-[640px] w-full"
                    >
                        <div class="flex flex-wrap items-center gap-2 pe-2">
                            <EventCalendarNav class="min-w-0 flex-1" />
                            <EventCalendarToolbar>
                                <SettingsMenu
                                    settings=settings
                                    has_hours=Memo::new(move |_| view.get().has_hours())
                                />
                                <Button size=ButtonSize::Sm on:click=add_event>
                                    <Icon icon=lucide::PLUS_ICON class="size-4" />
                                    "New event"
                                </Button>
                            </EventCalendarToolbar>
                        </div>
                        <EventCalendarContent />
                    </EventCalendar>
                </CardContent>
            </Card>
        </div>
    }
}
