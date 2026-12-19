//! Infrastructure: state of each service over 90 days, live latency and log, and the incident in progress.

use leptos::prelude::*;
use rustui::date::{DateLocale, Moment, TimeZone, locale, use_now, use_today};
use rustui::icons::lucide;
use rustui::*;
use std::time::Duration;

const LOCALE: &str = "fr-FR";
static DATES: &DateLocale = &locale::FR;

/// How often a new measure arrives, and how many the chart keeps.
const STEP: i64 = 2;
const POINTS: i64 = 60;
const DAYS: i64 = 90;

struct Service {
    name: &'static str,
    about: &'static str,
    /// Usual 95th percentile of the response time, in milliseconds.
    latency: f64,
    /// Response time the team commits to.
    target: f64,
    /// Share of failed requests.
    errors: f64,
    /// Requests per second.
    traffic: f64,
    /// Days ago and minutes of interruption.
    outages: &'static [(i64, u32)],
}

const SERVICES: [Service; 6] = [
    Service {
        name: "Paiement",
        about: "Règlement et création des commandes",
        latency: 610.0,
        target: 400.0,
        errors: 0.019,
        traffic: 84.0,
        outages: &[(0, 23), (31, 6), (72, 41)],
    },
    Service {
        name: "API publique",
        about: "Partenaires et applications mobiles",
        latency: 142.0,
        target: 250.0,
        errors: 0.0008,
        traffic: 1240.0,
        outages: &[(18, 9)],
    },
    Service {
        name: "Recherche",
        about: "Index du catalogue",
        latency: 88.0,
        target: 150.0,
        errors: 0.0003,
        traffic: 412.0,
        outages: &[(44, 64), (45, 12)],
    },
    Service {
        name: "Webhooks",
        about: "Évènements envoyés aux partenaires",
        latency: 205.0,
        target: 500.0,
        errors: 0.0041,
        traffic: 133.0,
        outages: &[],
    },
    Service {
        name: "Images",
        about: "Redimensionnement et cache",
        latency: 46.0,
        target: 120.0,
        errors: 0.0001,
        traffic: 2890.0,
        outages: &[(63, 4)],
    },
    Service {
        name: "Base de données",
        about: "Une primaire et deux répliques",
        latency: 12.0,
        target: 30.0,
        errors: 0.0,
        traffic: 5120.0,
        outages: &[(72, 38)],
    },
];

/// Place, share of the traffic and extra latency.
const REGIONS: [(&str, f64, f64); 4] =
    [("Francfort", 0.44, 0.92), ("Paris", 0.27, 1.0), ("Virginie", 0.19, 1.18), ("Singapour", 0.10, 1.46)];

impl Service {
    fn is_slow(&self) -> bool {
        self.latency > self.target
    }

    fn minutes_down(&self, days_ago: i64) -> u32 {
        self.outages.iter().find(|(day, _)| *day == days_ago).map_or(0, |(_, minutes)| *minutes)
    }

    fn uptime(&self) -> f64 {
        let down: u32 = self.outages.iter().map(|(_, minutes)| minutes).sum();
        1.0 - f64::from(down) / (DAYS as f64 * 24.0 * 60.0)
    }

    /// Sample measure at a given step: 50th, 95th and 99th percentiles. Replace with your monitoring data.
    fn measure(&self, step: i64) -> [f64; 3] {
        let noise = |salt: f64| ((step as f64 * 12.9898 + salt + self.latency).sin() * 43_758.547).rem_euclid(1.0);
        let wave = 1.0 + 0.08 * (step as f64 / 9.0).sin();
        let p95 = self.latency * wave * (0.94 + 0.12 * noise(1.0));
        [p95 * (0.42 + 0.04 * noise(2.0)), p95, p95 * (1.35 + 0.3 * noise(3.0))].map(f64::round)
    }
}

fn number(value: f64, digits: u8) -> String {
    NumberFormat { maximum_fraction_digits: Some(digits), ..NumberFormat::default() }.format(value, LOCALE)
}

fn percent(value: f64, digits: u8) -> String {
    NumberFormat {
        style: NumberStyle::Percent,
        minimum_fraction_digits: Some(digits),
        maximum_fraction_digits: Some(digits),
        ..NumberFormat::default()
    }
    .format(value, LOCALE)
}

fn clock(moment: Moment) -> String {
    TimeZone::LOCAL.wall(moment).format_in("HH:mm:ss", DATES)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Level {
    Info,
    Warning,
    Error,
}

impl Level {
    fn label(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }

    fn tone(self) -> &'static str {
        match self {
            Self::Info => "text-muted-foreground",
            Self::Warning => "text-amber-700 dark:text-amber-400",
            Self::Error => "text-destructive",
        }
    }
}

/// Service, level and message. The log goes round this list.
const MESSAGES: [(usize, Level, &str); 12] = [
    (1, Level::Info, "GET /v2/orders 200 in 131 ms"),
    (0, Level::Error, "POST /payments 504 after 10 000 ms, provider=mollie"),
    (4, Level::Info, "cache hit 98.2%, 41 320 objects"),
    (2, Level::Info, "index refreshed, 18 204 documents in 1.4 s"),
    (0, Level::Warning, "connection pool at 92%, 8 requests queued"),
    (5, Level::Info, "checkpoint complete, 214 MB written"),
    (3, Level::Warning, "delivery retry 3 of 8, partner=colis-express"),
    (1, Level::Info, "POST /v2/carts 201 in 97 ms"),
    (0, Level::Error, "POST /payments 504 after 10 000 ms, provider=mollie"),
    (5, Level::Info, "replica lag 0.2 s"),
    (3, Level::Info, "214 events delivered"),
    (0, Level::Info, "switched to provider=adyen for 20% of payments"),
];

/// Newest measure, the service shown and whether new measures are drawn.
#[derive(Clone, Copy)]
struct Monitor {
    step: RwSignal<i64>,
    service: RwSignal<usize>,
    paused: RwSignal<bool>,
}

#[component]
fn Header(monitor: Monitor) -> impl IntoView {
    let slow = SERVICES.iter().filter(|service| service.is_slow()).count();
    view! {
        <header class="flex flex-wrap items-center gap-x-4 gap-y-3">
            <div class="me-auto">
                <h1 class="cn-font-heading text-xl font-semibold tracking-tight">"Production"</h1>
                <p class="text-muted-foreground text-sm">
                    {format!("{} services sur {} tiennent leur objectif", SERVICES.len() - slow, SERVICES.len())}
                </p>
            </div>
            <span class="text-muted-foreground text-sm tabular-nums">
                {move || {
                    let at = clock(Moment::from_millis(monitor.step.get() * STEP * 1000));
                    if monitor.paused.get() { format!("En pause depuis {at}") } else { format!("Mis à jour à {at}") }
                }}
            </span>
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                on:click=move |_| monitor.paused.update(|paused| *paused = !*paused)
            >
                <Icon icon=Signal::derive(move || if monitor.paused.get() { lucide::PLAY_ICON } else { lucide::PAUSE_ICON }) />
                {move || if monitor.paused.get() { "Reprendre" } else { "Pause" }}
            </Button>
        </header>
    }
}

/// One thin bar per day. Pointing at a day writes its date and what happened in place of the 90-day figure.
#[component]
fn ServiceRow(monitor: Monitor, index: usize) -> impl IntoView {
    let today = use_today();
    let service = &SERVICES[index];
    let pointed = RwSignal::new(None::<i64>);
    let chosen = Signal::derive(move || monitor.service.get() == index);
    let summary = move || match pointed.get() {
        None => format!("{} sur {DAYS} jours", percent(service.uptime(), 2)),
        Some(day) => {
            let date = today.get().add_days(-day).format_in("d MMM", DATES);
            match service.minutes_down(day) {
                0 => format!("{date} : aucune interruption"),
                minutes => format!("{date} : {minutes} min d'arrêt"),
            }
        }
    };
    let day = move |day: i64| {
        let color = match service.minutes_down(day) {
            0 => "bg-emerald-600/70 dark:bg-emerald-500/60",
            1..15 => "bg-amber-500",
            _ => "bg-red-600 dark:bg-red-500",
        };
        view! {
            <span class="flex h-full flex-1 px-[0.5px]" on:pointerenter=move |_| pointed.set(Some(day))>
                <span class=format!("w-full rounded-[1px] {color}") />
            </span>
        }
    };
    let (state, variant) =
        if service.is_slow() { ("Lent", BadgeVariant::WarningLight) } else { ("Normal", BadgeVariant::SuccessLight) };
    view! {
        <li>
            <button
                type="button"
                aria-pressed=move || chosen.get().to_string()
                on:click=move |_| monitor.service.set(index)
                class="hover:bg-muted/40 aria-pressed:bg-muted/70 focus-visible:ring-ring/50 grid w-full grid-cols-[minmax(0,1fr)_auto] items-center gap-x-6 gap-y-2 px-(--card-spacing) py-3 text-start outline-none focus-visible:ring-3 focus-visible:ring-inset sm:grid-cols-[11rem_minmax(0,1fr)_5.5rem]"
            >
                <span class="min-w-0">
                    <span class="block text-sm font-medium">{service.name}</span>
                    <span class="text-muted-foreground block truncate text-xs">{service.about}</span>
                </span>
                <span class="max-sm:order-3 max-sm:col-span-2">
                    <span
                        class="flex h-6"
                        role="img"
                        aria-label=format!("Disponible à {} sur {DAYS} jours", percent(service.uptime(), 2))
                        on:pointerleave=move |_| pointed.set(None)
                    >
                        {(0..DAYS).rev().map(day).collect_view()}
                    </span>
                    <span class="text-muted-foreground mt-1 block text-xs tabular-nums">{summary}</span>
                </span>
                <span class="flex flex-col items-end gap-1">
                    <Badge variant=variant>{state}</Badge>
                    <span class="text-muted-foreground text-xs tabular-nums">
                        {move || format!("{} ms", number(service.measure(monitor.step.get())[1], 0))}
                    </span>
                </span>
            </button>
        </li>
    }
}

#[component]
fn Services(monitor: Monitor) -> impl IntoView {
    view! {
        <Card class="gap-0 overflow-hidden pb-0">
            <CardHeader class="border-b">
                <CardTitle>"Services"</CardTitle>
                <CardDescription>
                    "Interruptions par jour, et temps de réponse de 95 requêtes sur 100"
                </CardDescription>
            </CardHeader>
            <ul class="divide-y">
                {(0..SERVICES.len()).map(|index| view! { <ServiceRow monitor=monitor index=index /> }).collect_view()}
            </ul>
        </Card>
    }
}

/// The slower the percentile, the stronger the line.
fn latency_config() -> ChartConfig {
    ChartConfig::new()
        .entry("p99", ChartEntry::new("99 sur 100").theme("#92400e", "#fbbf24"))
        .entry("p95", ChartEntry::new("95 sur 100").theme("#d97706", "#d97706"))
        .entry("p50", ChartEntry::new("La moitié").theme("#f0b45c", "#92400e"))
        .entry("target", ChartEntry::new("Objectif, 95 sur 100").color("var(--muted-foreground)"))
}

#[component]
fn Latency(monitor: Monitor) -> impl IntoView {
    let service = move || &SERVICES[monitor.service.get()];
    let rows = Signal::derive(move || {
        let (last, service) = (monitor.step.get(), service());
        let row = |step: i64| {
            let [p50, p95, p99] = service.measure(step);
            ChartRow::new([
                ("time", ChartValue::from(clock(Moment::from_millis(step * STEP * 1000)))),
                ("p50", p50.into()),
                ("p95", p95.into()),
                ("p99", p99.into()),
                ("target", service.target.into()),
            ])
        };
        (last - POINTS + 1..=last).map(row).collect::<Vec<_>>()
    });
    let amount = |item: ChartTooltipItem| {
        let name = latency_config().label(&item.name).unwrap_or_default().to_string();
        let color = format!("background:var(--color-{})", item.name);
        let value = number(item.value.number().unwrap_or_default(), 0);
        view! {
            <span class="my-auto h-0.5 w-3 shrink-0 rounded-full" style=color />
            <span class="text-muted-foreground flex-1">{name}</span>
            <span class="text-foreground ms-3 font-medium tabular-nums">{format!("{value} ms")}</span>
        }
    };
    let line = |key: &'static str, width: f64| {
        view! {
            <Line
                data_key=key
                stroke=format!("var(--color-{key})")
                stroke_width=width
                curve=CurveType::Monotone
                dot=false
                animated=false
            />
        }
    };
    let region = move |(place, share, extra): (&'static str, f64, f64)| {
        view! {
            <TableRow>
                <TableCell class="ps-(--card-spacing)">{place}</TableCell>
                <TableCell class="text-end tabular-nums">{move || number(service().traffic * share, 0)}</TableCell>
                <TableCell class="text-end tabular-nums">
                    {move || format!("{} ms", number(service().measure(monitor.step.get())[1] * extra, 0))}
                </TableCell>
                <TableCell class="pe-(--card-spacing) text-end tabular-nums">
                    {move || percent(service().errors * extra, 2)}
                </TableCell>
            </TableRow>
        }
    };
    view! {
        <Card class="gap-0 pb-0">
            <CardHeader>
                <CardTitle>{move || format!("{} : temps de réponse", service().name)}</CardTitle>
                <CardDescription>"Deux dernières minutes, en millisecondes"</CardDescription>
            </CardHeader>
            <CardContent class="pt-4 pb-4">
                <ChartContainer config=latency_config() class="aspect-auto h-56 w-full">
                    <LineChart data=rows margin=ChartMargin::new(8.0, 8.0, 0.0, 0.0)>
                        <CartesianGrid vertical=false />
                        <XAxis data_key="time" tick_line=false axis_line=false tick_margin=8.0 min_tick_gap=48.0 />
                        <YAxis tick_line=false axis_line=false width=44.0 tick_count=4 />
                        <ChartTooltip>
                            <ChartTooltipContent class="min-w-48" formatter=amount />
                        </ChartTooltip>
                        <Line
                            data_key="target"
                            stroke="var(--color-target)"
                            stroke_width=1.5
                            stroke_dasharray="6 4"
                            dot=false
                            animated=false
                        />
                        {line("p50", 2.0)}
                        {line("p95", 2.0)}
                        {line("p99", 2.0)}
                        <ChartLegend>
                            <ChartLegendContent class="flex-wrap gap-y-1" />
                        </ChartLegend>
                    </LineChart>
                </ChartContainer>
            </CardContent>
            <Table class="border-t">
                <TableHeader>
                    <TableRow>
                        <TableHead class="ps-(--card-spacing)">"Région"</TableHead>
                        <TableHead class="text-end">"Requêtes/s"</TableHead>
                        <TableHead class="text-end">"Réponse"</TableHead>
                        <TableHead class="pe-(--card-spacing) text-end">"Erreurs"</TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>{REGIONS.map(region).collect_view()}</TableBody>
            </Table>
        </Card>
    }
}

#[component]
fn Incident() -> impl IntoView {
    let now = use_now();
    let started = StoredValue::new(now.get_untracked().add_minutes(-23));
    let at = move |minutes: i64| {
        let wall = TimeZone::LOCAL.wall(started.get_value().add_minutes(minutes));
        wall.format_in("HH:mm", DATES)
    };
    // Minutes after the start, author and text.
    let updates = RwSignal::new(vec![
        (0, "Alerte", "Les paiements par Mollie dépassent 10 secondes dans toutes les régions."),
        (
            4,
            "Anouk Peeters",
            "Leur page d'état confirme un incident. Aucune donnée perdue : les commandes restent en file.",
        ),
        (15, "Dries Maes", "20 % des paiements passent par Adyen. Les erreurs sont tombées de 6 à 2 %."),
    ]);
    let closed = RwSignal::new(false);
    let more = RwSignal::new(false);
    let shift = move |_| {
        more.set(true);
        updates.update(|updates| updates.push((23, "Vous", "Tous les paiements passent par Adyen.")));
        toast::success("Paiements basculés vers Adyen").description("Mollie reste configuré en secours.").show();
    };
    let close = move |_| {
        closed.set(true);
        updates.update(|updates| updates.push((23, "Vous", "Incident clos.")));
    };
    let update = move |(index, (minutes, author, text)): (usize, (i64, &'static str, &'static str))| {
        view! {
            <TimelineItem step=index as f64 + 1.0>
                <TimelineHeader>
                    <TimelineDate>{format!("{}, {author}", at(minutes))}</TimelineDate>
                </TimelineHeader>
                <TimelineIndicator />
                <TimelineSeparator />
                <TimelineContent class="text-foreground">{text}</TimelineContent>
            </TimelineItem>
        }
    };
    let state =
        Signal::derive(move || if closed.get() { BadgeVariant::SuccessLight } else { BadgeVariant::WarningLight });
    view! {
        <Card>
            <CardHeader>
                <CardTitle>"Paiements lents"</CardTitle>
                <CardDescription>{format!("Depuis {}, 2 personnes dessus", at(0))}</CardDescription>
                <CardAction>
                    <Badge variant=state>{move || if closed.get() { "Clos" } else { "En cours" }}</Badge>
                </CardAction>
            </CardHeader>
            <CardContent>
                {move || {
                    let updates = updates.get();
                    let count = updates.len() as f64;
                    view! {
                        <Timeline value=count>{updates.into_iter().enumerate().map(update).collect_view()}</Timeline>
                    }
                }}
            </CardContent>
            <CardFooter class="flex-wrap gap-2">
                <Button size=ButtonSize::Sm disabled=more on:click=shift>
                    "Tout basculer vers Adyen"
                </Button>
                <Button size=ButtonSize::Sm variant=ButtonVariant::Outline disabled=closed on:click=close>
                    "Clore l'incident"
                </Button>
            </CardFooter>
        </Card>
    }
}

#[component]
fn Log(monitor: Monitor) -> impl IntoView {
    let only = RwSignal::new(false);
    let problems = RwSignal::new(false);
    let lines = Memo::new(move |_| {
        let last = monitor.step.get();
        let (only, problems) = (only.get().then(|| monitor.service.get()), problems.get());
        let line = |step: i64| (step, MESSAGES[step.rem_euclid(MESSAGES.len() as i64) as usize]);
        let keep = |(_, (service, level, _)): &(i64, (usize, Level, &str))| {
            only.is_none_or(|only| only == *service) && (!problems || *level != Level::Info)
        };
        (last - 150..=last).rev().map(line).filter(keep).take(14).collect::<Vec<_>>()
    });
    let filter = |id: &'static str, value: RwSignal<bool>, label: Signal<String>| {
        view! {
            <Label html_for=id class="flex items-center gap-2 text-sm font-normal">
                <Switch id=id size=SwitchSize::Sm checked=value on_checked_change=move |on| value.set(on) />
                {label}
            </Label>
        }
    };
    let service = Signal::derive(move || format!("{} seulement", SERVICES[monitor.service.get()].name));
    view! {
        <Card class="gap-0 overflow-hidden pb-0">
            <CardHeader class="flex flex-wrap items-center gap-x-5 gap-y-2 border-b">
                <CardTitle class="me-auto">"Journal"</CardTitle>
                {filter("log-service", only, service)}
                {filter("log-problems", problems, Signal::stored("Alertes et erreurs".to_string()))}
            </CardHeader>
            <ol class="h-80 overflow-auto py-2 font-mono text-xs leading-6" tabindex="0" aria-label="Journal, du plus récent au plus ancien">
                <For each=move || lines.get() key=|(step, _)| *step let((step, (service, level, text)))>
                    <li class="hover:bg-muted/50 flex gap-4 px-(--card-spacing) whitespace-nowrap">
                        <time class="text-muted-foreground">{clock(Moment::from_millis(step * STEP * 1000))}</time>
                        <span class=format!("w-14 shrink-0 {}", level.tone())>{level.label()}</span>
                        <span class="w-32 shrink-0">{SERVICES[service].name}</span>
                        <span>{text}</span>
                    </li>
                </For>
            </ol>
        </Card>
    }
}

#[component]
pub fn Operations() -> impl IntoView {
    let now = use_now();
    let monitor = Monitor {
        step: RwSignal::new(now.get_untracked().millis() / 1000 / STEP),
        service: RwSignal::new(0),
        paused: RwSignal::new(false),
    };
    // Measures arrive while the page is open; a hidden tab catches up on the next one.
    Effect::new(move |_| {
        let tick = move || {
            if !monitor.paused.get_untracked() {
                monitor.step.set(Moment::now().millis() / 1000 / STEP);
            }
        };
        if let Ok(timer) = set_interval_with_handle(tick, Duration::from_secs(STEP as u64)) {
            on_cleanup(move || timer.clear());
        }
    });
    view! {
        <div class="bg-background min-h-svh">
            <div class="mx-auto max-w-[90rem] space-y-4 p-4 lg:space-y-6 lg:p-6">
                <Header monitor=monitor />
                <div class="grid grid-cols-1 items-start gap-4 lg:gap-6 xl:grid-cols-[minmax(0,5fr)_minmax(0,4fr)]">
                    <Services monitor=monitor />
                    <Latency monitor=monitor />
                    <Log monitor=monitor />
                    <Incident />
                </div>
            </div>
        </div>
        <Toaster position=ToastPosition::BottomRight />
    }
}
