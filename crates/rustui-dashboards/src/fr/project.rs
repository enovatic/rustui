//! Project planning: one list of tasks, shown as a timeline and as a board, with who is overloaded and what is late.

use leptos::prelude::*;
use rustui::date::{Date, DateLocale, TimeZone, locale, use_today};
use rustui::icons::lucide;
use rustui::*;

static DATES: &DateLocale = &locale::FR;
/// 1 for Monday.
const WEEK_START: u32 = 1;

fn gantt_labels() -> GanttLabels {
    GanttLabels {
        today: "Aujourd'hui",
        previous: "Période précédente",
        next: "Période suivante",
        week: |number| format!("S{number},"),
        week_days: ("d", "d MMM"),
        resources: "Tâches",
        select_view: "Échelle de temps",
        zoom_in: "Agrandir",
        zoom_out: "Réduire",
        resize_panel: "Changer la largeur de la liste",
        jump_to_bar: |title| format!("Aller à {title}"),
        progress: |percent| format!("{percent} % terminé"),
        scales: ["Jour", "Semaine", "Mois", "Trimestre", "Année"],
        event_range: |_, start, end, _, locale| {
            let last = end.date.add_days(-1);
            format!("{} – {}", start.format_in("d MMM", locale), last.format_in("d MMM", locale))
        },
        ..GanttLabels::default()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    ToDo,
    InProgress,
    Review,
    Done,
}

const STATUSES: [Status; 4] = [Status::ToDo, Status::InProgress, Status::Review, Status::Done];

impl Status {
    fn id(self) -> &'static str {
        match self {
            Self::ToDo => "todo",
            Self::InProgress => "progress",
            Self::Review => "review",
            Self::Done => "done",
        }
    }

    fn from_id(id: &str) -> Self {
        STATUSES.into_iter().find(|status| status.id() == id).unwrap_or(Self::ToDo)
    }

    fn label(self) -> &'static str {
        match self {
            Self::ToDo => "À faire",
            Self::InProgress => "En cours",
            Self::Review => "À vérifier",
            Self::Done => "Terminé",
        }
    }

    fn color(self) -> &'static str {
        match self {
            Self::ToDo => "var(--color-stone-400)",
            Self::InProgress => "var(--color-sky-600)",
            Self::Review => "var(--color-amber-500)",
            Self::Done => "var(--color-emerald-600)",
        }
    }
}

struct Person {
    name: &'static str,
    initials: &'static str,
    role: &'static str,
}

const TEAM: [Person; 5] = [
    Person { name: "Maud Renard", initials: "MR", role: "Architecte principale" },
    Person { name: "Idris Bello", initials: "IB", role: "Structure" },
    Person { name: "Sana Haddad", initials: "SH", role: "Architecture intérieure" },
    Person { name: "Wout Maes", initials: "WM", role: "Conducteur de travaux" },
    Person { name: "Lena Fischer", initials: "LF", role: "Éclairage" },
];

const PHASES: [&str; 4] = ["Permis", "Structure", "Intérieur", "Livraison"];

#[derive(Clone, PartialEq)]
struct Task {
    id: String,
    title: String,
    /// Index in `PHASES`.
    phase: usize,
    /// Index in `TEAM`.
    owner: usize,
    start: Date,
    days: i64,
    progress: f64,
    status: Status,
}

impl Task {
    /// Last day of work, included.
    fn last_day(&self) -> Date {
        self.start.add_days(self.days - 1)
    }

    fn is_late(&self, today: Date) -> bool {
        self.status != Status::Done && self.last_day() < today
    }

    /// A finished task is complete and one not started is at zero.
    fn set_status(&mut self, status: Status) {
        self.status = status;
        self.progress = match status {
            Status::ToDo => 0.0,
            Status::Done => 100.0,
            _ => self.progress.clamp(5.0, 95.0),
        };
    }
}

/// Title, phase, owner, first day counted from this week's Monday, length, progress and status.
type Plan = (&'static str, usize, usize, i64, i64, f64, Status);

#[rustfmt::skip]
const PLAN: [Plan; 16] = [
    ("Relevé du patrimoine", 0, 0, -25, 9, 100.0, Status::Done),
    ("Permis de construire", 0, 0, -18, 12, 100.0, Status::Done),
    ("Dossier incendie", 0, 3, -9, 6, 80.0, Status::Review),
    ("Contrôle des poutres", 1, 1, -14, 10, 100.0, Status::Done),
    ("Nouvel escalier", 1, 1, -4, 16, 45.0, Status::InProgress),
    ("Cage d'ascenseur", 1, 3, 1, 12, 15.0, Status::InProgress),
    ("Isolation du sol", 1, 3, 10, 7, 0.0, Status::ToDo),
    ("Plan salle de lecture", 2, 2, -7, 10, 70.0, Status::InProgress),
    ("Plans des rayonnages", 2, 2, 2, 8, 20.0, Status::InProgress),
    ("Étude d'éclairage", 2, 4, -2, 9, 60.0, Status::Review),
    ("Panneaux acoustiques", 2, 2, 7, 12, 0.0, Status::ToDo),
    ("Devis du mobilier", 2, 0, 7, 5, 0.0, Status::ToDo),
    ("Échantillons de lampes", 2, 4, 8, 5, 0.0, Status::ToDo),
    ("Signalétique", 3, 2, 14, 8, 0.0, Status::ToDo),
    ("Visite de sécurité", 3, 3, 21, 3, 0.0, Status::ToDo),
    ("Remise des clés", 3, 0, 26, 2, 0.0, Status::ToDo),
];

fn tasks(today: Date) -> Vec<Task> {
    let monday = today.start_of_week(WEEK_START);
    let task = |(index, (title, phase, owner, start, days, progress, status)): (usize, Plan)| Task {
        id: format!("task-{index}"),
        title: title.to_string(),
        phase,
        owner,
        start: monday.add_days(start),
        days,
        progress,
        status,
    };
    PLAN.into_iter().enumerate().map(task).collect()
}

/// Everything the page shares: the tasks, the person the views are limited to and the task being edited.
#[derive(Clone, Copy)]
struct Project {
    today: Signal<Date>,
    tasks: RwSignal<Vec<Task>>,
    person: RwSignal<Option<usize>>,
    edited: RwSignal<Option<String>>,
}

impl Project {
    fn change(self, id: &str, change: impl FnOnce(&mut Task)) {
        self.tasks.update(|tasks| {
            if let Some(task) = tasks.iter_mut().find(|task| task.id == id) {
                change(task);
            }
        });
    }

    fn visible(self) -> Vec<Task> {
        let person = self.person.get();
        self.tasks.read().iter().filter(|task| person.is_none_or(|person| task.owner == person)).cloned().collect()
    }
}

fn short(date: Date) -> String {
    date.format_in("d MMM", DATES)
}

#[component]
fn PersonAvatar(person: usize, #[prop(optional, into)] class: String) -> impl IntoView {
    let person = &TEAM[person];
    view! {
        <Avatar size=AvatarSize::Sm class=class attr:title=person.name>
            <AvatarFallback>{person.initials}</AvatarFallback>
        </Avatar>
    }
}

#[component]
fn Summary(project: Project) -> impl IntoView {
    let Project { today, tasks, .. } = project;
    // Long tasks weigh more than short ones.
    let done = Memo::new(move |_| {
        let tasks = tasks.read();
        let days: i64 = tasks.iter().map(|task| task.days).sum();
        tasks.iter().map(|task| task.progress * task.days as f64).sum::<f64>() / days.max(1) as f64
    });
    let handover = Memo::new(move |_| tasks.read().iter().map(Task::last_day).max().unwrap_or(today.get()));
    let late = Memo::new(move |_| tasks.read().iter().filter(|task| task.is_late(today.get())).count());
    view! {
        <div class="flex flex-wrap items-end gap-x-10 gap-y-4">
            <div class="me-auto">
                <h1 class="cn-font-heading text-2xl font-semibold tracking-tight">"Rénovation de la bibliothèque du port"</h1>
                <p class="text-muted-foreground mt-1 text-sm">
                    {move || {
                        let days = handover.get().days_since(today.get());
                        format!("Livraison le {}, dans {days} jours", handover.get().format_in("d MMMM yyyy", DATES))
                    }}
                </p>
            </div>
            <Progress value=done class="w-full gap-2 sm:w-64">
                <ProgressLabel>"Avancement"</ProgressLabel>
                <span class="text-muted-foreground ms-auto text-sm tabular-nums">
                    {move || format!("{:.0} %", done.get())}
                </span>
            </Progress>
            <Badge
                size=BadgeSize::Lg
                variant=Signal::derive(move || {
                    if late.get() == 0 { BadgeVariant::SuccessLight } else { BadgeVariant::DestructiveLight }
                })
            >
                {move || match late.get() {
                    0 => "Aucun retard".to_string(),
                    1 => "1 tâche en retard".to_string(),
                    count => format!("{count} tâches en retard"),
                }}
            </Badge>
        </div>
    }
}

#[component]
fn Timeline(project: Project) -> impl IntoView {
    let is_mobile = use_is_mobile();
    let rows = Signal::derive(move || {
        let mut tasks = project.visible();
        tasks.sort_by_key(|task| task.start);
        let phase = |(index, name): (usize, &&str)| {
            let tasks = tasks.iter().filter(|task| task.phase == index);
            let tasks = tasks.map(|task| GanttResource::new(task.id.clone(), task.title.clone()));
            GanttResource::group(format!("phase-{index}"), *name, tasks.collect::<Vec<_>>())
        };
        PHASES.iter().enumerate().map(phase).filter(|phase| !phase.children.is_empty()).collect::<Vec<_>>()
    });
    let bars = Signal::derive(move || {
        let bar = |task: Task| ScheduleEvent {
            all_day: true,
            color: Some(task.status.color().to_string()),
            resource_id: Some(task.id.clone()),
            progress: Some(task.progress),
            ..ScheduleEvent::new(
                task.id,
                task.title,
                TimeZone::LOCAL.midnight(task.start),
                TimeZone::LOCAL.midnight(task.start.add_days(task.days)),
            )
        };
        project.visible().into_iter().map(bar).collect::<Vec<_>>()
    });
    // A bar that was moved or stretched gives its dates back to the task.
    let moved = move |events: Vec<ScheduleEvent>| {
        project.tasks.update(|tasks| {
            for event in events {
                let Some(task) = tasks.iter_mut().find(|task| task.id == event.id) else { continue };
                task.start = TimeZone::LOCAL.date(event.start);
                task.days = TimeZone::LOCAL.date(event.end).days_since(task.start).max(1);
            }
        });
    };
    let owner = move |row: GanttRow| {
        let tasks = project.tasks.read();
        let owner = tasks.iter().find(|task| task.id == row.resource.id).map(|task| task.owner);
        owner.map(|owner| view! { <PersonAvatar person=owner class="size-6" /> })
    };
    view! {
        <Gantt
            resources=rows
            events=bars
            on_events_change=moved
            on_event_click=move |(task, _): (Occurrence, _)| project.edited.set(Some(task.event.id.clone()))
            default_scale=GanttScale::Month
            locale=DATES
            labels=gantt_labels()
            week_starts_on=WEEK_START
            off_days=OffDays::from(true)
            columns=Signal::derive(move || {
                // On a phone, the chart needs the room more than the initials do.
                if is_mobile.get() { Vec::new() } else { vec![GanttColumn::new("owner", "", owner).width(52.0)] }
            })
            default_zoom=0.5
            tree_panel=Signal::derive(move || {
                let (width, names) = if is_mobile.get() { (140.0, 140.0) } else { (250.0, 198.0) };
                GanttTreePanel { width, name_column_width: names, ..GanttTreePanel::default() }
            })
            class="h-[34rem] w-full"
        >
            <GanttNav />
            <GanttView />
        </Gantt>
    }
}

#[component]
fn TaskCard(project: Project, task: Task) -> impl IntoView {
    let late = task.is_late(project.today.get_untracked());
    let id = task.id.clone();
    view! {
        <KanbanItem value=task.id>
            <KanbanItemHandle>
                <Card size=CardSize::Sm class="gap-2">
                    <CardContent class="space-y-2">
                        <p class="text-sm leading-snug font-medium">
                            <button
                                type="button"
                                class="cursor-pointer text-start underline-offset-4 hover:underline"
                                on:click=move |_| project.edited.set(Some(id.clone()))
                            >
                                {task.title}
                            </button>
                        </p>
                        <div class="text-muted-foreground flex items-center gap-2 text-xs">
                            <PersonAvatar person=task.owner class="size-5 [&_*]:text-[0.625rem]" />
                            <span class="truncate">{PHASES[task.phase]}</span>
                            <span class=if late { "text-destructive ms-auto shrink-0 font-medium" } else { "ms-auto shrink-0" }>
                                {short(task.start.add_days(task.days - 1))}
                            </span>
                        </div>
                    </CardContent>
                </Card>
            </KanbanItemHandle>
        </KanbanItem>
    }
}

#[component]
fn Board(project: Project) -> impl IntoView {
    let columns = Memo::new(move |_| {
        let tasks = project.visible();
        let column = |status: Status| {
            let tasks = tasks.iter().filter(|task| task.status == status);
            (status.id().to_string(), tasks.cloned().collect::<Vec<_>>())
        };
        STATUSES.map(column).to_vec()
    });
    // The board gives back the columns it shows: the tasks of other people keep their place after them.
    let moved = move |next: KanbanColumns<Task>| {
        project.tasks.update(|tasks| {
            let mut ordered = Vec::with_capacity(tasks.len());
            for (column, cards) in next {
                let status = Status::from_id(&column);
                ordered.extend(cards.into_iter().map(|mut task| {
                    if task.status != status {
                        task.set_status(status);
                    }
                    task
                }));
            }
            tasks.retain(|task| !ordered.iter().any(|other| other.id == task.id));
            ordered.append(tasks);
            *tasks = ordered;
        });
    };
    let column = move |status: Status| {
        let cards = Memo::new(move |_| {
            let columns = columns.read();
            columns.iter().find(|(id, _)| id == status.id()).map(|(_, tasks)| tasks.clone()).unwrap_or_default()
        });
        view! {
            <KanbanColumn value=status.id() class="bg-muted/50 flex flex-col gap-2 rounded-lg p-2">
                <h3 class="flex items-center gap-2 px-1.5 pt-1 text-sm font-medium">
                    <span class="size-2 rounded-full" style=format!("background:{}", status.color()) />
                    {status.label()}
                    <span class="text-muted-foreground font-normal tabular-nums">{move || cards.read().len()}</span>
                </h3>
                <KanbanColumnContent value=status.id() class="flex min-h-24 flex-1 flex-col gap-2">
                    <For each=move || cards.get() key=|task| (task.id.clone(), task.title.clone(), task.owner, task.last_day()) let:task>
                        <TaskCard project=project task=task />
                    </For>
                </KanbanColumnContent>
            </KanbanColumn>
        }
    };
    view! {
        <Kanban value=columns on_value_change=moved get_item_value=|task: &Task| task.id.clone() class="overflow-x-auto p-3">
            <KanbanBoard class="grid min-w-[58rem] grid-cols-4 items-stretch gap-3 sm:grid-cols-4">
                {STATUSES.map(column).collect_view()}
            </KanbanBoard>
            <KanbanOverlay class="bg-muted/40 rounded-lg border border-dashed" />
        </Kanban>
    }
}

/// Working days of a person over the next ten.
fn load(tasks: &[Task], person: usize, today: Date) -> i64 {
    let working = (0..14).map(|day| today.add_days(day)).filter(|date| !matches!(date.weekday(), 0 | 6));
    let tasks = || tasks.iter().filter(|task| task.owner == person && task.status != Status::Done);
    working.map(|date| tasks().filter(|task| task.start <= date && date <= task.last_day()).count() as i64).sum()
}

#[component]
fn Team(project: Project) -> impl IntoView {
    const CAPACITY: i64 = 10;
    let row = move |index: usize| {
        let person = &TEAM[index];
        let days = Memo::new(move |_| load(&project.tasks.read(), index, project.today.get()));
        let chosen = Signal::derive(move || project.person.get() == Some(index));
        let width = move || format!("width:{}%", (days.get() * 100 / CAPACITY).min(100));
        let bar = move || {
            let color = if days.get() > CAPACITY { "bg-destructive" } else { "bg-foreground/70" };
            format!("h-full rounded-full transition-[width] {color}")
        };
        view! {
            <li>
                <button
                    type="button"
                    aria-pressed=move || chosen.get().to_string()
                    on:click=move |_| project.person.set((!chosen.get_untracked()).then_some(index))
                    class="hover:bg-muted/60 aria-pressed:bg-muted focus-visible:ring-ring/50 flex w-full items-center gap-3 rounded-md px-2 py-2 text-start outline-none focus-visible:ring-3"
                >
                    <PersonAvatar person=index />
                    <span class="min-w-0 flex-1">
                        <span class="block truncate text-sm font-medium">{person.name}</span>
                        <span class="text-muted-foreground block truncate text-xs">{person.role}</span>
                    </span>
                    <span class="bg-muted h-1.5 w-24 shrink-0 overflow-hidden rounded-full sm:w-40" aria-hidden="true">
                        <span class=bar style=width style:display="block" />
                    </span>
                    <span class="w-20 shrink-0 text-end text-sm tabular-nums">
                        {move || format!("{} sur {CAPACITY} j", days.get())}
                    </span>
                </button>
            </li>
        }
    };
    view! {
        <Card>
            <CardHeader>
                <CardTitle>"Charge de travail"</CardTitle>
                <CardDescription>
                    "Jours de tâche sur les deux prochaines semaines. Choisissez une personne pour ne voir que ses tâches."
                </CardDescription>
            </CardHeader>
            <CardContent>
                <ul class="-mx-2 -my-1">{(0..TEAM.len()).map(row).collect_view()}</ul>
            </CardContent>
        </Card>
    }
}

/// Late tasks first, then the ones waiting for someone to check them.
#[component]
fn Attention(project: Project) -> impl IntoView {
    let waiting = Memo::new(move |_| {
        let today = project.today.get();
        let tasks = project.tasks.read();
        let mut tasks: Vec<Task> =
            tasks.iter().filter(|task| task.is_late(today) || task.status == Status::Review).cloned().collect();
        tasks.sort_by_key(Task::last_day);
        tasks
    });
    let row = move |task: Task| {
        let today = project.today.get();
        let (id, opened) = (task.id.clone(), task.id.clone());
        let note = if task.is_late(today) {
            let days = today.days_since(task.last_day());
            if days == 1 { "1 jour de retard".to_string() } else { format!("{days} jours de retard") }
        } else {
            format!("Prévu le {}", short(task.last_day()))
        };
        let tone = if task.is_late(today) { "text-destructive text-xs" } else { "text-muted-foreground text-xs" };
        let approve = move |_| project.change(&id, |task| task.set_status(Status::Done));
        view! {
            <li class="flex items-center gap-3 py-2.5">
                <PersonAvatar person=task.owner />
                <div class="min-w-0 flex-1">
                    <button
                        type="button"
                        class="block max-w-full truncate text-sm font-medium underline-offset-4 hover:underline"
                        on:click=move |_| project.edited.set(Some(opened.clone()))
                    >
                        {task.title}
                    </button>
                    <p class=tone>{note}</p>
                </div>
                <Button size=ButtonSize::Sm variant=ButtonVariant::Outline on:click=approve>
                    <Icon icon=lucide::CHECK_ICON />
                    "Terminé"
                </Button>
            </li>
        }
    };
    view! {
        <Card>
            <CardHeader>
                <CardTitle>"En retard ou à vérifier"</CardTitle>
                <CardDescription>"Par date prévue"</CardDescription>
            </CardHeader>
            <CardContent>
                <ul class="-my-2.5 divide-y">
                    {move || {
                        let waiting = waiting.get();
                        if waiting.is_empty() {
                            view! {
                                <li class="text-muted-foreground py-2.5 text-sm">"Toutes les tâches sont à l'heure et vérifiées."</li>
                            }
                                .into_any()
                        } else {
                            waiting.into_iter().map(row).collect_view().into_any()
                        }
                    }}
                </ul>
            </CardContent>
        </Card>
    }
}

#[component]
fn TaskDialog(project: Project) -> impl IntoView {
    // The last task stays readable while the window closes.
    let shown = Memo::new(move |previous: Option<&Option<String>>| {
        project.edited.get().or_else(|| previous.cloned().flatten())
    });
    let task =
        Memo::new(move |_| project.tasks.read().iter().find(|task| Some(&task.id) == shown.read().as_ref()).cloned());
    let change = move |change: &dyn Fn(&mut Task)| {
        if let Some(id) = shown.get_untracked() {
            project.change(&id, change);
        }
    };
    let close = move |open: bool| {
        if !open {
            project.edited.set(None);
        }
    };
    let title = Signal::derive(move || task.read().as_ref().map(|task| task.title.clone()).unwrap_or_default());
    let dates = move || {
        let task = task.read();
        task.as_ref()
            .map(|task| format!("{}, du {} au {}", PHASES[task.phase], short(task.start), short(task.last_day())))
    };
    let status = Signal::derive(move || task.read().as_ref().map_or(Status::ToDo, |task| task.status).id().to_string());
    let owner = Signal::derive(move || task.read().as_ref().map_or(0, |task| task.owner).to_string());
    let progress = Signal::derive(move || task.read().as_ref().map_or(0.0, |task| task.progress));
    let statuses = STATUSES.map(|status| (status.id().to_string(), status.label().to_string())).to_vec();
    let people = TEAM.iter().enumerate().map(|(index, person)| (index.to_string(), person.name.to_string()));
    let people = StoredValue::new(people.collect::<Vec<_>>());
    let statuses = StoredValue::new(statuses);
    let set_title = move |ev| change(&|task| task.title = event_target_value(&ev));
    let set_status = move |id: String| change(&|task| task.set_status(Status::from_id(&id)));
    let set_owner = move |index: String| change(&|task| task.owner = index.parse().unwrap_or(task.owner));
    let set_progress = move |values: Vec<f64>| change(&|task| task.progress = values[0]);
    let choice = |(value, label): (String, String)| view! { <SelectItem value=value>{label}</SelectItem> };
    view! {
        <Dialog open=Signal::derive(move || project.edited.read().is_some()) on_open_change=close>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>{title}</DialogTitle>
                    <DialogDescription>{dates}</DialogDescription>
                </DialogHeader>
                <FieldGroup>
                    <Field>
                        <FieldLabel html_for="task-title">"Nom"</FieldLabel>
                        <Input
                            attr:id="task-title"
                            prop:value=title
                            on:input=set_title
                        />
                    </Field>
                    <div class="grid gap-4 sm:grid-cols-2">
                        <Field>
                            <FieldLabel html_for="task-status">"Statut"</FieldLabel>
                            <Select
                                items=statuses.get_value()
                                value=status
                                on_value_change=set_status
                            >
                                <SelectTrigger id="task-status" class="w-full">
                                    <SelectValue />
                                </SelectTrigger>
                                <SelectContent>
                                    {statuses.get_value().into_iter().map(choice).collect_view()}
                                </SelectContent>
                            </Select>
                        </Field>
                        <Field>
                            <FieldLabel html_for="task-owner">"Confiée à"</FieldLabel>
                            <Select
                                items=people.get_value()
                                value=owner
                                on_value_change=set_owner
                            >
                                <SelectTrigger id="task-owner" class="w-full">
                                    <SelectValue />
                                </SelectTrigger>
                                <SelectContent>
                                    {people.get_value().into_iter().map(choice).collect_view()}
                                </SelectContent>
                            </Select>
                        </Field>
                    </div>
                    <Field>
                        <div class="flex justify-between">
                            <FieldLabel attr:id="task-progress">"Avancement"</FieldLabel>
                            <span class="text-muted-foreground text-sm tabular-nums">
                                {move || format!("{:.0} %", progress.get())}
                            </span>
                        </div>
                        <Slider
                            labelled_by="task-progress"
                            value=Signal::derive(move || vec![progress.get()])
                            step=5.0
                            on_value_change=set_progress
                        />
                    </Field>
                </FieldGroup>
                <DialogFooter>
                    <DialogClose render=button_as(ButtonVariant::Default, ButtonSize::Default)>"Fermer"</DialogClose>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    }
}

#[component]
pub fn ProjectPlanning() -> impl IntoView {
    let today = use_today();
    let project = Project {
        today,
        tasks: RwSignal::new(tasks(today.get_untracked())),
        person: RwSignal::new(None),
        edited: RwSignal::new(None),
    };
    let added = StoredValue::new(0);
    let add = move |_| {
        added.update_value(|added| *added += 1);
        let id = format!("new-{}", added.get_value());
        project.tasks.update(|tasks| {
            tasks.push(Task {
                id: id.clone(),
                title: "Nouvelle tâche".to_string(),
                phase: 2,
                owner: project.person.get_untracked().unwrap_or(0),
                start: today.get_untracked(),
                days: 3,
                progress: 0.0,
                status: Status::ToDo,
            });
        });
        project.edited.set(Some(id));
    };
    let only = move || {
        project.person.get().map(|person| {
            view! {
                <Button variant=ButtonVariant::Secondary size=ButtonSize::Sm on:click=move |_| project.person.set(None)>
                    {TEAM[person].name}
                    <Icon icon=lucide::XICON />
                    <span class="sr-only">"Voir les tâches de tout le monde"</span>
                </Button>
            }
        })
    };
    view! {
        <div class="bg-background min-h-svh">
            <header class="border-b">
                <div class="mx-auto flex h-14 max-w-7xl items-center gap-4 px-4 lg:px-6">
                    <span class="flex items-center gap-2 text-sm font-semibold">
                        <Icon icon=lucide::RULER_ICON class="size-4" />
                        "Atelier Quai 9"
                    </span>
                    <nav aria-label="Principale" class="text-muted-foreground ms-2 hidden gap-5 text-sm sm:flex">
                        <a href="#" aria-current="page" class="text-foreground font-medium">
                            "Projets"
                        </a>
                        <a href="#" class="hover:text-foreground">
                            "Clients"
                        </a>
                        <a href="#" class="hover:text-foreground">
                            "Factures"
                        </a>
                    </nav>
                    <Avatar class="ms-auto">
                        <AvatarFallback>"MR"</AvatarFallback>
                    </Avatar>
                </div>
            </header>
            <div class="mx-auto max-w-7xl space-y-6 px-4 py-6 lg:px-6">
                <Summary project=project />
                <Tabs default_value="timeline" class="gap-3">
                    <div class="flex flex-wrap items-center gap-3">
                        <TabsList>
                            <TabsTrigger value="timeline">
                                <Icon icon=lucide::GANTT_CHART_ICON />
                                "Planning"
                            </TabsTrigger>
                            <TabsTrigger value="board">
                                <Icon icon=lucide::KANBAN_ICON />
                                "Tableau"
                            </TabsTrigger>
                        </TabsList>
                        {only}
                        <Button size=ButtonSize::Sm class="ms-auto" on:click=add>
                            <Icon icon=lucide::PLUS_ICON />
                            "Ajouter une tâche"
                        </Button>
                    </div>
                    <Card class="overflow-hidden py-0">
                        <TabsContent value="timeline">
                            <Timeline project=project />
                        </TabsContent>
                        <TabsContent value="board">
                            <Board project=project />
                        </TabsContent>
                    </Card>
                </Tabs>
                <div class="grid items-start gap-6 lg:grid-cols-2">
                    <Team project=project />
                    <Attention project=project />
                </div>
            </div>
            <TaskDialog project=project />
        </div>
    }
}
