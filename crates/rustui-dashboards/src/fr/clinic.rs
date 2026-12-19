//! Clinic schedule: one column per practitioner, who is waiting, and the first free slot for those who want to come sooner.

use leptos::ev::{MouseEvent, SubmitEvent};
use leptos::prelude::*;
use rustui::date::{Date, DateLocale, Moment, TimeZone, locale, use_now};
use rustui::icons::{IconData, lucide};
use rustui::*;

static DATES: &DateLocale = &locale::FR;
const ZONE: TimeZone = TimeZone::LOCAL;
/// Opening hours, Monday to Friday.
const OPENS: i64 = 8;
const CLOSES: i64 = 18;
/// Appointments start every quarter of an hour.
const STEP: i64 = 15;

fn calendar_labels() -> EventCalendarLabels {
    EventCalendarLabels {
        today: "Aujourd'hui",
        previous: "Précédent",
        next: "Suivant",
        all_day: "Journée",
        no_events: "Aucun rendez-vous",
        select_view: "Vue",
        go_to_date: "Aller à une date",
        drop_not_allowed: "Déjà pris",
        views: ["Mois", "Semaine", "Jour", "", "Liste", "Praticiens"],
        day_title: "EEEE d MMMM",
        month_title: "MMMM yyyy",
        time_grid_day_header: "EEE d",
        time_gutter: "HH:mm",
        time_gutter_minute: "HH:mm",
        event_time: "HH:mm",
        ..EventCalendarLabels::default()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Booked,
    Arrived,
    InSession,
    Done,
    Missed,
}

impl State {
    const ALL: [Self; 5] = [Self::Arrived, Self::InSession, Self::Booked, Self::Done, Self::Missed];

    fn label(self) -> &'static str {
        match self {
            Self::Booked => "À venir",
            Self::Arrived => "En attente",
            Self::InSession => "En séance",
            Self::Done => "Terminé",
            Self::Missed => "Absent",
        }
    }

    fn color(self) -> &'static str {
        match self {
            Self::Booked => "var(--color-sky-600)",
            Self::Arrived => "var(--color-amber-500)",
            Self::InSession => "var(--color-emerald-600)",
            Self::Done => "var(--color-stone-400)",
            Self::Missed => "var(--color-rose-600)",
        }
    }

    fn icon(self) -> IconData {
        match self {
            Self::Booked => lucide::CLOCK_ICON,
            Self::Arrived => lucide::ARMCHAIR_ICON,
            Self::InSession => lucide::ACTIVITY_ICON,
            Self::Done => lucide::CHECK_ICON,
            Self::Missed => lucide::USER_X2_ICON,
        }
    }

    /// The usual next step, and the button that takes it.
    fn next(self) -> Option<(Self, &'static str)> {
        match self {
            Self::Booked => Some((Self::Arrived, "Est arrivé")),
            Self::Arrived => Some((Self::InSession, "Commencer la séance")),
            Self::InSession => Some((Self::Done, "Terminer la séance")),
            Self::Done | Self::Missed => None,
        }
    }
}

struct Practitioner {
    name: &'static str,
    first_name: &'static str,
    /// Time off, every day: title, start and length in minutes.
    away: &'static [(&'static str, i64, i64)],
}

const TEAM: [Practitioner; 4] = [
    Practitioner { name: "Élise Charlier", first_name: "Élise", away: &[("Pause de midi", 720, 60)] },
    Practitioner { name: "Mehdi Saïdi", first_name: "Mehdi", away: &[("Pause de midi", 750, 60)] },
    Practitioner { name: "Nora Janssens", first_name: "Nora", away: &[("Pause de midi", 735, 60)] },
    Practitioner {
        name: "Tom Verhaegen",
        first_name: "Tom",
        away: &[("Pause de midi", 720, 60), ("Visites scolaires", 870, 210)],
    },
];

/// Name and length in minutes.
const TREATMENTS: [(&str, i64); 7] = [
    ("Premier bilan", 45),
    ("Mal de dos", 30),
    ("Rééducation du genou", 45),
    ("Rééducation de l'épaule", 45),
    ("Drainage lymphatique", 60),
    ("Après une opération", 45),
    ("Kiné respiratoire", 30),
];

/// The day: practitioner, start in minutes, treatment, patient, and sessions used out of those prescribed.
const DAY: [(usize, i64, usize, &str, (u32, u32)); 27] = [
    (0, 480, 2, "Inès Lambert", (5, 9)),
    (0, 540, 5, "Karel De Smet", (2, 18)),
    (0, 600, 2, "Oscar Petit", (9, 9)),
    (0, 660, 0, "Salma Idrissi", (1, 9)),
    (0, 795, 2, "Hugo Marchal", (3, 9)),
    (0, 855, 3, "Anneke Bos", (7, 9)),
    (0, 930, 5, "Paul Nguyen", (11, 18)),
    (0, 990, 0, "Mila Kovac", (1, 9)),
    (1, 480, 1, "Dries Aerts", (4, 9)),
    (1, 510, 1, "Fatou Diallo", (6, 9)),
    (1, 555, 0, "Laurent Gilles", (1, 9)),
    (1, 600, 1, "Eva Martens", (8, 9)),
    (1, 645, 1, "Yanis Amrani", (2, 9)),
    (1, 690, 3, "Martine Dupuis", (9, 9)),
    (1, 840, 1, "Jonas Willems", (3, 9)),
    (1, 870, 1, "Rosa Ferrari", (5, 9)),
    (1, 930, 3, "Simon Leclercq", (1, 9)),
    (2, 510, 4, "Brigitte Moens", (12, 30)),
    (2, 585, 4, "Claire Dubois", (21, 30)),
    (2, 660, 4, "Hanna Peeters", (30, 30)),
    (2, 810, 4, "Samira Tahiri", (8, 30)),
    (2, 900, 4, "Godelieve Maes", (17, 30)),
    (3, 540, 6, "Léon Fontaine", (4, 9)),
    (3, 570, 6, "Nina Baert", (6, 9)),
    (3, 615, 2, "Adam Rousseau", (2, 9)),
    (3, 675, 6, "Juliette Simon", (7, 9)),
    (3, 795, 5, "Wim Claeys", (14, 18)),
];
/// Index in `DAY` of the patient who did not come.
const ABSENT: usize = 23;

#[derive(Clone, PartialEq)]
struct Appointment {
    id: u32,
    patient: String,
    /// Index in `TREATMENTS`.
    treatment: usize,
    /// Index in `TEAM`.
    with: usize,
    start: Moment,
    minutes: i64,
    /// Sessions used, this one included, out of those prescribed.
    sessions: (u32, u32),
    state: State,
    arrived: Option<Moment>,
}

impl Appointment {
    fn range(&self) -> MomentRange {
        MomentRange::new(self.start, self.start.add_minutes(self.minutes))
    }

    fn event(&self) -> ScheduleEvent {
        let MomentRange { start, end } = self.range();
        ScheduleEvent {
            color: Some(self.state.color().to_string()),
            resource_id: Some(self.with.to_string()),
            // What has begun no longer moves.
            read_only: self.state != State::Booked,
            data: Some(ScheduleData::new(self.clone())),
            ..ScheduleEvent::new(self.id.to_string(), self.patient.as_str(), start, end)
        }
    }
}

/// A patient who would like to come sooner, with the usual practitioner.
#[derive(Clone, PartialEq)]
struct Request {
    patient: &'static str,
    treatment: usize,
    with: usize,
    sessions: (u32, u32),
}

const REQUESTS: [Request; 3] = [
    Request { patient: "Lucie Franssen", treatment: 1, with: 1, sessions: (3, 9) },
    Request { patient: "Omar Kaddouri", treatment: 2, with: 0, sessions: (6, 9) },
    Request { patient: "Greta Nys", treatment: 4, with: 2, sessions: (10, 30) },
];

fn hour(moment: Moment) -> String {
    ZONE.wall(moment).format_in("HH:mm", DATES)
}

/// The hour alone today, with the day before it otherwise.
fn when(moment: Moment, now: Moment) -> String {
    let pattern = if ZONE.date(moment) == ZONE.date(now) { "HH:mm" } else { "EEE d, HH:mm" };
    ZONE.wall(moment).format_in(pattern, DATES)
}

fn duration(minutes: i64) -> String {
    match (minutes / 60, minutes % 60) {
        (0, minutes) => format!("{minutes} min"),
        (hours, 0) => format!("{hours} h"),
        (hours, minutes) => format!("{hours} h {minutes:02}"),
    }
}

fn is_open(day: Date) -> bool {
    (1..=5).contains(&day.weekday())
}

/// Today follows the clock: what is over is done and the next patients are waiting. When the clinic is closed, the
/// sample day stops at 10:40. The other days of this week and the next are booked too, with a few gaps.
fn sample(now: Moment) -> Vec<Appointment> {
    let today = ZONE.date(now);
    let elapsed = now.minutes_since(ZONE.midnight(today));
    let clock = if (OPENS * 60..CLOSES * 60).contains(&elapsed) { elapsed } else { 640 };
    let mut appointments = Vec::new();
    for offset in 0..12 {
        let day = today.start_of_week(1).add_days(offset);
        if day != today && !is_open(day) {
            continue;
        }
        let shift = offset as usize;
        for (index, (with, start, treatment, patient, sessions)) in DAY.into_iter().enumerate() {
            if day != today && (index + shift).is_multiple_of(4) {
                continue;
            }
            let patient = if day == today { patient } else { DAY[(index + shift * 5) % DAY.len()].3 };
            let minutes = TREATMENTS[treatment].1;
            // People arrive 20 to 31 minutes early.
            let arrival = start - 20 - (index as i64 * 7) % 12;
            let state = if day < today {
                State::Done
            } else if day > today {
                State::Booked
            } else if index == ABSENT && start <= clock {
                State::Missed
            } else if start + minutes <= clock {
                State::Done
            } else if start <= clock {
                State::InSession
            } else if arrival <= clock {
                State::Arrived
            } else {
                State::Booked
            };
            appointments.push(Appointment {
                id: appointments.len() as u32,
                patient: patient.to_string(),
                treatment,
                with,
                start: ZONE.midnight(day).add_minutes(start),
                minutes,
                sessions,
                state,
                arrived: (state == State::Arrived).then(|| now.add_minutes(arrival - clock)),
            });
        }
    }
    appointments
}

/// Lunches and visits of a practitioner, on one day.
fn away(with: usize, day: Date) -> Vec<(&'static str, MomentRange)> {
    let midnight = ZONE.midnight(day);
    let absence = |(title, start, minutes): &(&'static str, i64, i64)| {
        let start = midnight.add_minutes(*start);
        (*title, MomentRange::new(start, start.add_minutes(*minutes)))
    };
    TEAM[with].away.iter().map(absence).collect()
}

/// A new appointment being written.
#[derive(Clone, PartialEq)]
struct Draft {
    patient: String,
    treatment: usize,
    with: usize,
    start: Option<Moment>,
    day: Date,
}

/// The appointments and what is open on top of them.
#[derive(Clone, Copy)]
struct Desk {
    now: Signal<Moment>,
    appointments: RwSignal<Vec<Appointment>>,
    requests: RwSignal<Vec<Request>>,
    opened: RwSignal<Option<u32>>,
    draft: RwSignal<Draft>,
    writing: RwSignal<bool>,
    /// "all" or an index in `TEAM`.
    shown: RwSignal<String>,
}

impl Desk {
    fn new(now: Signal<Moment>) -> Self {
        let start = now.get_untracked();
        let draft = Draft { patient: String::new(), treatment: 0, with: 0, start: None, day: ZONE.date(start) };
        Self {
            now,
            appointments: RwSignal::new(sample(start)),
            requests: RwSignal::new(REQUESTS.to_vec()),
            opened: RwSignal::new(None),
            draft: RwSignal::new(draft),
            writing: RwSignal::new(false),
            shown: RwSignal::new("all".to_string()),
        }
    }

    fn change(self, id: u32, change: impl FnOnce(&mut Appointment)) {
        self.appointments.update(|appointments| {
            if let Some(appointment) = appointments.iter_mut().find(|appointment| appointment.id == id) {
                change(appointment);
            }
        });
    }

    fn set_state(self, id: u32, state: State) {
        let now = self.now.get_untracked();
        self.change(id, |appointment| {
            appointment.state = state;
            appointment.arrived = (state == State::Arrived).then_some(now);
        });
    }

    /// Whether a practitioner can take this slot, the appointment `except` put aside.
    fn is_free(self, with: usize, slot: MomentRange, except: Option<u32>) -> bool {
        let day = ZONE.date(slot.start);
        let midnight = ZONE.midnight(day);
        let taken = |one: &Appointment| one.with == with && Some(one.id) != except && one.range().overlaps(slot);
        slot.start >= midnight.add_minutes(OPENS * 60)
            && slot.end <= midnight.add_minutes(CLOSES * 60)
            && !away(with, day).iter().any(|(_, range)| range.overlaps(slot))
            && !self.appointments.read().iter().any(taken)
    }

    /// Free starts of one day, from now on.
    fn free_starts(self, with: usize, day: Date, minutes: i64) -> Vec<Moment> {
        let (now, midnight) = (self.now.get(), ZONE.midnight(day));
        let starts = (OPENS * 60..CLOSES * 60).step_by(STEP as usize).map(|start| midnight.add_minutes(start));
        let is_free = |start: &Moment| {
            *start >= now && self.is_free(with, MomentRange::new(*start, start.add_minutes(minutes)), None)
        };
        starts.filter(is_free).collect()
    }

    /// First free start in the next two weeks.
    fn first_free(self, with: usize, minutes: i64) -> Option<Moment> {
        let today = ZONE.date(self.now.get());
        let mut days = (0..14).map(|offset| today.add_days(offset)).filter(|day| is_open(*day));
        days.find_map(|day| self.free_starts(with, day, minutes).first().copied())
    }

    fn add(self, patient: String, treatment: usize, with: usize, start: Moment, sessions: (u32, u32)) -> u32 {
        let id = self.appointments.read_untracked().iter().map(|one| one.id + 1).max().unwrap_or(0);
        let minutes = TREATMENTS[treatment].1;
        let state = State::Booked;
        let added = Appointment { id, patient, treatment, with, start, minutes, sessions, state, arrived: None };
        self.appointments.update(|appointments| appointments.push(added));
        id
    }

    fn remove(self, id: u32) -> Option<Appointment> {
        let mut removed = None;
        self.appointments.update(|appointments| {
            let index = appointments.iter().position(|one| one.id == id);
            removed = index.map(|index| appointments.remove(index));
        });
        removed
    }

    fn write(self, with: usize, day: Date, start: Option<Moment>) {
        self.draft.set(Draft { patient: String::new(), treatment: 0, with, start, day });
        self.writing.set(true);
    }

    /// What the calendar shows: lunches, visits and appointments.
    fn events(self) -> Vec<ScheduleEvent> {
        let shown = self.shown.get();
        let is_shown = |with: usize| shown == "all" || shown == with.to_string();
        let monday = ZONE.date(self.now.get()).start_of_week(1);
        let mut events = Vec::new();
        for with in (0..TEAM.len()).filter(|with| is_shown(*with)) {
            for day in (-7..21).map(|offset| monday.add_days(offset)).filter(|day| is_open(*day)) {
                for (index, (title, range)) in away(with, day).into_iter().enumerate() {
                    let id = format!("away-{with}-{index}-{}", day.format("yyyy-MM-dd"));
                    events.push(ScheduleEvent {
                        color: Some("var(--muted-foreground)".to_string()),
                        resource_id: Some(with.to_string()),
                        read_only: true,
                        ..ScheduleEvent::new(id, title, range.start, range.end)
                    });
                }
            }
        }
        let appointments = self.appointments.read();
        events.extend(appointments.iter().filter(|one| is_shown(one.with)).map(Appointment::event));
        events
    }

    /// Takes over the new times of the appointments moved in the calendar.
    fn follow(self, events: &[ScheduleEvent]) {
        self.appointments.update(|appointments| {
            for appointment in appointments {
                let id = appointment.id.to_string();
                let Some(event) = events.iter().find(|event| event.id == id) else { continue };
                appointment.start = event.start;
                appointment.minutes = event.end.minutes_since(event.start);
                if let Some(with) = event.resource_id.as_ref().and_then(|with| with.parse().ok()) {
                    appointment.with = with;
                }
            }
        });
    }
}

const CHIP: &str = "bg-[color-mix(in_oklab,var(--ec-event-color)_15%,var(--background))] \
    hover:bg-[color-mix(in_oklab,var(--ec-event-color)_25%,var(--background))] \
    dark:bg-[color-mix(in_oklab,var(--ec-event-color)_25%,var(--background))] \
    dark:hover:bg-[color-mix(in_oklab,var(--ec-event-color)_35%,var(--background))]";

/// The patient, then the treatment when the block is tall enough.
fn chip(state: EventCalendarEventState) -> Option<AnyView> {
    let segment = state.segment.get();
    let appointment = segment.occurrence.event.data.as_ref()?.get::<Appointment>()?.clone();
    let is_tall = appointment.minutes >= 45;
    let treatment = is_tall.then(|| {
        view! { <span class="truncate text-[11px] opacity-80">{TREATMENTS[appointment.treatment].0}</span> }
    });
    let content = view! {
        <span class=cn!("flex size-full min-w-0 flex-col", if is_tall { "" } else { "justify-center" })>
            <span class="flex min-w-0 items-center gap-1.5">
                <Icon icon=appointment.state.icon() class="size-3 shrink-0 text-(--ec-event-color)" />
                <span class="sr-only">{appointment.state.label()}</span>
                <span class="truncate font-medium">{appointment.patient}</span>
                <span class="ms-auto shrink-0 text-[11px] tabular-nums opacity-80 max-sm:hidden">{hour(appointment.start)}</span>
            </span>
            {treatment}
        </span>
    };
    Some(content.into_any())
}

/// How the day is going. The dots are the legend of the schedule.
#[component]
fn DayCounts(desk: Desk) -> impl IntoView {
    let count = move |state: State| {
        let today = ZONE.date(desk.now.get());
        let is_counted = |one: &&Appointment| one.state == state && ZONE.date(one.start) == today;
        desk.appointments.read().iter().filter(is_counted).count()
    };
    let figure = move |state: State| {
        view! {
            <li class="text-muted-foreground flex items-center gap-1.5 text-sm">
                <span class="size-2 shrink-0 rounded-full" style=format!("background-color:{}", state.color())></span>
                <span class="text-foreground font-semibold tabular-nums">{move || count(state)}</span>
                {state.label()}
            </li>
        }
    };
    view! {
        <ul aria-label="Rendez-vous du jour" class="flex flex-wrap items-center gap-x-5 gap-y-1">
            {State::ALL.map(figure).collect_view()}
        </ul>
    }
}

#[component]
fn WaitingRoom(desk: Desk) -> impl IntoView {
    let waiting = Memo::new(move |_| {
        let appointments = desk.appointments.read();
        let mut waiting: Vec<_> = appointments.iter().filter(|one| one.state == State::Arrived).cloned().collect();
        waiting.sort_by_key(|one| one.start);
        waiting
    });
    let row = move |one: Appointment| {
        let (id, start, arrived) = (one.id, one.start, one.arrived);
        let waited = move || arrived.map_or(0, |arrived| desk.now.get().minutes_since(arrived).max(0));
        let call = format!("Faire entrer {}", one.patient);
        view! {
            <li class="flex items-center gap-3 py-2.5">
                <button
                    type="button"
                    on:click=move |_| desk.opened.set(Some(id))
                    class="focus-visible:ring-ring/50 min-w-0 flex-1 rounded-sm text-start outline-none focus-visible:ring-3"
                >
                    <span class="block truncate text-sm font-medium">{one.patient}</span>
                    <span class="text-muted-foreground block truncate text-xs">
                        {format!("{}, {}", hour(start), TEAM[one.with].name)}
                    </span>
                </button>
                <span class="text-muted-foreground shrink-0 text-xs tabular-nums">
                    {move || format!("{} min", waited())}
                </span>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    attr:aria-label=call
                    on:click=move |_| desk.set_state(id, State::InSession)
                >
                    "Faire entrer"
                </Button>
            </li>
        }
    };
    view! {
        <section aria-label="Salle d'attente">
            <h2 class="text-sm font-semibold">"Salle d'attente"</h2>
            {move || {
                let waiting = waiting.get();
                if waiting.is_empty() {
                    return view! { <p class="text-muted-foreground py-3 text-sm">"Personne n'attend."</p> }.into_any();
                }
                view! { <ul class="divide-y">{waiting.into_iter().map(row).collect_view()}</ul> }.into_any()
            }}
        </section>
    }
}

/// Patients who want to come sooner. The slot offered follows the schedule: a cancellation shows up at once.
#[component]
fn Requests(desk: Desk) -> impl IntoView {
    let book = move |request: &Request, start: Moment| {
        let Request { patient, treatment, with, sessions } = *request;
        let id = desk.add(patient.to_string(), treatment, with, start, sessions);
        let before = desk.requests.get_untracked();
        desk.requests.update(|requests| requests.retain(|one| one.patient != patient));
        toast::success(format!("{patient}, rendez-vous fixé : {}", when(start, desk.now.get_untracked())))
            .action("Annuler", move |_| {
                desk.remove(id);
                desk.requests.set(before.clone());
            })
            .show();
    };
    let row = move |request: Request| {
        let Request { patient, treatment, with, .. } = request;
        let (name, minutes) = TREATMENTS[treatment];
        let free = Memo::new(move |_| desk.first_free(with, minutes));
        let action = move || {
            let Some(start) = free.get() else {
                return view! { <span class="text-muted-foreground text-xs">"Complet pour deux semaines"</span> }
                    .into_any();
            };
            let label = format!("Réserver {}", when(start, desk.now.get()));
            let full_label = format!("{label}, {patient}");
            let request = request.clone();
            view! {
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    class="tabular-nums"
                    attr:aria-label=full_label
                    on:click=move |_| book(&request, start)
                >
                    {label}
                </Button>
            }
            .into_any()
        };
        view! {
            <li class="flex items-center gap-3 py-2.5">
                <span class="min-w-0 flex-1">
                    <span class="block truncate text-sm font-medium">{patient}</span>
                    <span class="text-muted-foreground block truncate text-xs">
                        {format!("{name}, {}", TEAM[with].first_name)}
                    </span>
                </span>
                {action}
            </li>
        }
    };
    view! {
        <section aria-label="Aimeraient venir plus tôt">
            <h2 class="text-sm font-semibold">"Aimeraient venir plus tôt"</h2>
            {move || {
                let requests = desk.requests.get();
                if requests.is_empty() {
                    let text = "Tout le monde a un rendez-vous.";
                    return view! { <p class="text-muted-foreground py-3 text-sm">{text}</p> }.into_any();
                }
                view! { <ul class="divide-y">{requests.into_iter().map(row).collect_view()}</ul> }.into_any()
            }}
        </section>
    }
}

/// The team, as the choices of a list.
fn team() -> Vec<(String, String)> {
    TEAM.iter().enumerate().map(|(index, one)| (index.to_string(), one.name.to_string())).collect()
}

fn choice((value, label): (String, String)) -> impl IntoView {
    view! { <SelectItem value=value>{label}</SelectItem> }
}

/// One appointment: where the prescription stands, who takes it and what happens next.
#[component]
fn AppointmentSheet(desk: Desk, one: Appointment) -> impl IntoView {
    let (id, state, range, with) = (one.id, one.state, one.range(), one.with);
    let (used, prescribed) = one.sessions;
    let last = (used == prescribed).then(|| {
        view! {
            <Alert variant=AlertVariant::Warning>
                <Icon icon=lucide::FILE_TEXT_ICON />
                <AlertTitle>"Dernière séance prescrite"</AlertTitle>
                <AlertDescription>"Demander une nouvelle prescription avant de fixer la suivante."</AlertDescription>
            </Alert>
        }
    });
    // A colleague who already has someone at that time cannot be chosen.
    let colleague = move |(value, name): (String, String)| {
        let index: usize = value.parse().unwrap_or(with);
        let busy = index != with && !untrack(|| desk.is_free(index, range, Some(id)));
        let label = if busy { format!("{name} (occupé)") } else { name };
        view! { <SelectItem value=value disabled=busy>{label}</SelectItem> }
    };
    let cancel = move |_| {
        desk.opened.set(None);
        let Some(removed) = desk.remove(id) else { return };
        toast::success(format!("{} : rendez-vous annulé", removed.patient))
            .action("Annuler", move |_| desk.appointments.update(|all| all.push(removed.clone())))
            .show();
    };
    let next = state.next().map(|(next, label)| {
        view! {
            <Button on:click=move |_| desk.set_state(id, next)>
                <Icon icon=next.icon() />
                {label}
            </Button>
        }
    });
    let others = if state == State::Booked {
        view! {
            <Button variant=ButtonVariant::Outline on:click=move |_| desk.set_state(id, State::Missed)>
                "Absent"
            </Button>
            <Button variant=ButtonVariant::Ghost class="text-destructive" on:click=cancel>
                "Annuler le rendez-vous"
            </Button>
        }
        .into_any()
    } else {
        view! {
            <Button variant=ButtonVariant::Outline on:click=move |_| desk.set_state(id, State::Booked)>
                "Remettre en « à venir »"
            </Button>
        }
        .into_any()
    };
    view! {
        <SheetHeader>
            <SheetTitle>{one.patient}</SheetTitle>
            <SheetDescription>
                {format!("{}, {}", when(range.start, desk.now.get_untracked()), duration(one.minutes))}
            </SheetDescription>
        </SheetHeader>
        <div class="flex-1 space-y-6 overflow-y-auto px-4">
            <p class="flex items-center gap-2 text-sm">
                <span class="size-2 rounded-full" style=format!("background-color:{}", state.color())></span>
                {state.label()}
            </p>
            <Progress value=f64::from(used) / f64::from(prescribed) * 100.0>
                <ProgressLabel>{TREATMENTS[one.treatment].0}</ProgressLabel>
                <span class="text-muted-foreground ms-auto text-sm tabular-nums">
                    {format!("Séance {used} sur {prescribed}")}
                </span>
            </Progress>
            {last}
            <Field>
                <FieldLabel html_for="clinic-with">"Praticien"</FieldLabel>
                <Select
                    items=team()
                    value=with.to_string()
                    disabled=state != State::Booked
                    on_value_change=move |value: String| {
                        desk.change(id, |one| one.with = value.parse().unwrap_or(one.with));
                    }
                >
                    <SelectTrigger id="clinic-with" class="w-full">
                        <SelectValue />
                    </SelectTrigger>
                    <SelectContent>{team().into_iter().map(colleague).collect_view()}</SelectContent>
                </Select>
            </Field>
        </div>
        <SheetFooter>{next} {others}</SheetFooter>
    }
}

/// The appointment opened from the schedule or from the waiting room.
#[component]
fn Details(desk: Desk) -> impl IntoView {
    let found = Memo::new(move |last: Option<&Option<Appointment>>| {
        let id = desk.opened.get();
        let appointments = desk.appointments.read();
        let found = id.and_then(|id| appointments.iter().find(|one| one.id == id).cloned());
        // The sheet keeps its content while it closes.
        found.or_else(|| last.cloned().flatten())
    });
    let close = move |open: bool| {
        if !open {
            desk.opened.set(None);
        }
    };
    view! {
        <Sheet open=Signal::derive(move || desk.opened.read().is_some()) on_open_change=close>
            <SheetContent>
                {move || found.get().map(|one| view! { <AppointmentSheet desk=desk one=one /> })}
            </SheetContent>
        </Sheet>
    }
}

/// New appointment. Only the free times of the practitioner are offered.
#[component]
fn BookingForm(desk: Desk) -> impl IntoView {
    let draft = desk.draft;
    let starts = Memo::new(move |_| {
        let draft = draft.get();
        desk.free_starts(draft.with, draft.day, TREATMENTS[draft.treatment].1)
    });
    // The time asked for if it is free, the first one of the day otherwise.
    let start = Memo::new(move |_| {
        let (asked, starts) = (draft.read().start, starts.read());
        asked.filter(|asked| starts.contains(asked)).or_else(|| starts.first().copied())
    });
    let incomplete = Signal::derive(move || draft.read().patient.trim().is_empty() || start.get().is_none());
    let save = move |ev: SubmitEvent| {
        ev.prevent_default();
        let written = draft.get_untracked();
        let patient = written.patient.trim().to_string();
        let Some(start) = start.get_untracked().filter(|_| !patient.is_empty()) else { return };
        toast::success(format!("{patient}, rendez-vous fixé : {}", when(start, desk.now.get_untracked()))).show();
        desk.add(patient, written.treatment, written.with, start, (1, 9));
        desk.writing.set(false);
    };
    let day = move || ZONE.wall(ZONE.midnight(draft.read().day)).format_in("EEEE d MMMM", DATES);
    let treatments = || {
        let choice =
            |(index, (name, minutes)): (usize, (&str, i64))| (index.to_string(), format!("{name}, {minutes} min"));
        TREATMENTS.into_iter().enumerate().map(choice).collect::<Vec<_>>()
    };
    let times = Signal::derive(move || starts.get().into_iter().map(|at| (at.to_iso(), hour(at))).collect::<Vec<_>>());
    let pick_time = move |value: String| {
        let picked = starts.get_untracked().into_iter().find(|at| at.to_iso() == value);
        draft.update(|draft| draft.start = picked);
    };
    view! {
        <form on:submit=save class="contents">
            <DialogHeader>
                <DialogTitle>"Nouveau rendez-vous"</DialogTitle>
                <DialogDescription>{day}</DialogDescription>
            </DialogHeader>
            <FieldGroup>
                <Field>
                    <FieldLabel html_for="clinic-patient">"Patient"</FieldLabel>
                    <Input
                        attr:id="clinic-patient"
                        attr:autocomplete="off"
                        attr:placeholder="Prénom et nom"
                        prop:value=move || draft.read().patient.clone()
                        on:input=move |ev| draft.update(|draft| draft.patient = event_target_value(&ev))
                    />
                </Field>
                <Field>
                    <FieldLabel html_for="clinic-treatment">"Soin"</FieldLabel>
                    <Select
                        items=treatments()
                        value=Signal::derive(move || draft.read().treatment.to_string())
                        on_value_change=move |value: String| {
                            draft.update(|draft| draft.treatment = value.parse().unwrap_or(0));
                        }
                    >
                        <SelectTrigger id="clinic-treatment" class="w-full">
                            <SelectValue />
                        </SelectTrigger>
                        <SelectContent>{treatments().into_iter().map(choice).collect_view()}</SelectContent>
                    </Select>
                </Field>
                <div class="grid grid-cols-[1fr_7rem] gap-4">
                    <Field>
                        <FieldLabel html_for="clinic-person">"Praticien"</FieldLabel>
                        <Select
                            items=team()
                            value=Signal::derive(move || draft.read().with.to_string())
                            on_value_change=move |value: String| {
                                draft.update(|draft| draft.with = value.parse().unwrap_or(0));
                            }
                        >
                            <SelectTrigger id="clinic-person" class="w-full">
                                <SelectValue />
                            </SelectTrigger>
                            <SelectContent>{team().into_iter().map(choice).collect_view()}</SelectContent>
                        </Select>
                    </Field>
                    <Field>
                        <FieldLabel html_for="clinic-time">"Heure"</FieldLabel>
                        <Select
                            value=Signal::derive(move || start.get().map(Moment::to_iso).unwrap_or_default())
                            disabled=Signal::derive(move || starts.read().is_empty())
                            on_value_change=pick_time
                        >
                            <SelectTrigger id="clinic-time" class="w-full tabular-nums">
                                {move || start.get().map_or_else(|| "Complet".to_string(), hour)}
                            </SelectTrigger>
                            <SelectContent class="max-h-64">
                                {move || times.get().into_iter().map(choice).collect_view()}
                            </SelectContent>
                        </Select>
                    </Field>
                </div>
            </FieldGroup>
            <DialogFooter>
                <Button attr:r#type="submit" disabled=incomplete>
                    "Réserver"
                </Button>
            </DialogFooter>
        </form>
    }
}

#[component]
fn Schedule(desk: Desk, calendar: EventCalendarApi) -> impl IntoView {
    let resources = move || {
        let shown = desk.shown.get();
        let shown = team().into_iter().filter(|(index, _)| shown == "all" || shown == *index);
        shown.map(|(index, name)| EventCalendarResource::new(index, name)).collect::<Vec<_>>()
    };
    // Time booked out of the time on duty, on the day shown.
    let header = move |resource: EventCalendarResource| {
        let with: usize = resource.id.parse().unwrap_or(0);
        let booked = move || {
            let day = ZONE.date(calendar.date().unwrap_or_else(|| desk.now.get()));
            let off: i64 = away(with, day).iter().map(|(_, range)| range.end.minutes_since(range.start)).sum();
            let appointments = desk.appointments.read();
            let booked = appointments.iter().filter(|one| one.with == with && ZONE.date(one.start) == day);
            let booked: i64 = booked.map(|one| one.minutes).sum();
            format!("{} sur {}", duration(booked), duration((CLOSES - OPENS) * 60 - off))
        };
        view! {
            <span class="block min-w-0">
                <span class="block truncate text-sm font-medium">{resource.title}</span>
                <span class="text-muted-foreground block truncate text-xs font-normal tabular-nums">{booked}</span>
            </span>
        }
        .into_any()
    };
    let can_drop = move |update: ProposedUpdate| {
        let id = update.event.id.parse().ok();
        let with = update.resource_id.as_ref().and_then(|with| with.parse().ok());
        with.is_some_and(|with| untrack(|| desk.is_free(with, MomentRange::new(update.start, update.end), id)))
    };
    // The calendar shows the refusal with the first answer and applies it with the second.
    let update = move |update: ProposedUpdate| {
        if can_drop(update) { UpdateDecision::Accept } else { UpdateDecision::Reject }
    };
    let view = RwSignal::new(CalendarView::Resource);
    // A week is readable for one person only.
    let show_view = move |next: CalendarView| {
        if next == CalendarView::Week && desk.shown.get_untracked() == "all" {
            desk.shown.set("0".to_string());
        }
        view.set(next);
    };
    let show_person = move |person: String| {
        if person == "all" && view.get_untracked() == CalendarView::Week {
            view.set(CalendarView::Resource);
        }
        desk.shown.set(person);
    };
    let open = move |(occurrence, ev): (Occurrence, MouseEvent)| {
        // The sheet opens instead of selecting the event.
        ev.prevent_default();
        if let Ok(id) = occurrence.event.id.parse() {
            desk.opened.set(Some(id));
        }
    };
    let create = move |(slot, _): (ScheduleSlot, MouseEvent)| {
        let shown = desk.shown.get_untracked().parse().ok();
        let with = slot.resource_id.and_then(|with| with.parse().ok()).or(shown).unwrap_or(0);
        desk.write(with, ZONE.date(slot.start), Some(slot.start));
    };
    let follow = move |events: Vec<ScheduleEvent>| desk.follow(&events);
    // Nothing lasts all day here, and opaque blocks keep the hour lines out of the names.
    let classes = EventCalendarClasses {
        all_day_section: Some("hidden"),
        timed_chip: Some(CHIP),
        ..EventCalendarClasses::default()
    };
    let gestures = ScheduleInteractions { select_slot: false, ..ScheduleInteractions::default() };
    let no_weekends = EventCalendarViewSettings { weekends: Some(false), ..EventCalendarViewSettings::default() };
    let people = || [vec![("all".to_string(), "Toute l'équipe".to_string())], team()].concat();
    view! {
        <EventCalendar
            events=Signal::derive(move || desk.events())
            on_events_change=follow
            resources=Signal::derive(resources)
            view=view
            on_view_change=show_view
            views=vec![CalendarView::Resource, CalendarView::Week, CalendarView::Agenda]
            view_shortcuts=false
            api=calendar
            locale=DATES
            week_starts_on=1
            labels=calendar_labels()
            day_start_hour=OPENS
            day_end_hour=CLOSES
            scroll_to_hour=OPENS
            slot_duration=STEP
            snap_duration=STEP
            agenda_days=7
            default_view_settings=no_weekends
            default_interactions=gestures
            can_drop_event=can_drop
            on_event_update=update
            on_event_click=open
            on_slot_click=create
            render_event=chip
            classes=classes
            render_resource_header=header
            class="min-h-0 flex-1"
        >
            <div class="flex flex-wrap items-center gap-2 border-b pe-3">
                <EventCalendarNav class="min-w-0 flex-1 border-b-0" />
                <Select items=people() value=desk.shown on_value_change=show_person>
                    <SelectTrigger size=SelectSize::Sm class="w-40" attr:aria-label="Praticien affiché">
                        <SelectValue />
                    </SelectTrigger>
                    <SelectContent>{people().into_iter().map(choice).collect_view()}</SelectContent>
                </Select>
            </div>
            <EventCalendarContent />
        </EventCalendar>
    }
}

#[component]
pub fn Clinic() -> impl IntoView {
    let desk = Desk::new(use_now());
    let calendar = EventCalendarApi::new();
    let waiting = move || desk.appointments.read().iter().filter(|one| one.state == State::Arrived).count();
    let add = move |_| {
        let with = desk.shown.get_untracked().parse().unwrap_or(0);
        let day = untrack(|| calendar.date()).unwrap_or_else(|| desk.now.get_untracked());
        desk.write(with, ZONE.date(day), None);
    };
    view! {
        <div class="bg-background flex h-svh flex-col">
            <header class="flex shrink-0 flex-wrap items-center gap-x-6 gap-y-2 border-b px-4 py-3">
                <h1 class="cn-font-heading flex items-center gap-2 text-base font-semibold">
                    <Icon icon=lucide::CALENDAR_DAYS_ICON class="size-5" />
                    "Kinésithérapie Rivage"
                </h1>
                <div class="max-md:order-last max-md:w-full">
                    <DayCounts desk=desk />
                </div>
                <div class="ms-auto flex items-center gap-2">
                    <div class="lg:hidden">
                        <Sheet>
                            <SheetTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Sm)>
                                <Icon icon=lucide::ARMCHAIR_ICON />
                                <span class="max-sm:sr-only">"En attente"</span>
                                {waiting}
                            </SheetTrigger>
                            <SheetContent>
                                <SheetHeader class="sr-only">
                                    <SheetTitle>"Salle d'attente"</SheetTitle>
                                </SheetHeader>
                                <div class="space-y-8 overflow-y-auto p-4 pt-12">
                                    <WaitingRoom desk=desk />
                                    <Requests desk=desk />
                                </div>
                            </SheetContent>
                        </Sheet>
                    </div>
                    <Button size=ButtonSize::Sm on:click=add>
                        <Icon icon=lucide::PLUS_ICON />
                        <span class="max-sm:sr-only">"Nouveau rendez-vous"</span>
                    </Button>
                </div>
            </header>
            <div class="flex min-h-0 flex-1">
                <main class="flex min-w-0 flex-1 flex-col">
                    <Schedule desk=desk calendar=calendar />
                </main>
                <aside class="w-80 shrink-0 space-y-8 overflow-y-auto border-s p-4 max-lg:hidden">
                    <WaitingRoom desk=desk />
                    <Requests desk=desk />
                </aside>
            </div>
        </div>
        <Details desk=desk />
        <Dialog open=desk.writing on_open_change=move |open: bool| desk.writing.set(open)>
            <DialogContent class="sm:max-w-md">
                <BookingForm desk=desk />
            </DialogContent>
        </Dialog>
        <Toaster position=ToastPosition::TopCenter />
    }
}
