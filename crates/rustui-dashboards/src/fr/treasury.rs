//! Company cash: balances, an eight-week forecast that follows the invoices to pay, and spending against budget.

use leptos::prelude::*;
use rustui::date::{Date, DateLocale, locale, use_today};
use rustui::icons::{IconData, lucide};
use rustui::*;

const LOCALE: &str = "fr-FR";
static DATES: &DateLocale = &locale::FR;
/// 1 for Monday.
const WEEK_START: u32 = 1;

/// The balance must not go below this amount.
const FLOOR: f64 = 35_000.0;
/// How long a payment can be pushed back.
const DELAY: i64 = 14;

static GRID: DataGridI18n = DataGridI18n {
    select_row: "Choisir la facture",
    select_all: "Choisir toutes les factures",
    sort_ascending: "Croissant",
    sort_descending: "Décroissant",
    empty: "Aucune facture à payer",
    ..DEFAULT_DATA_GRID_I18N
};

/// Name, bank, icon and balance.
const ACCOUNTS: [(&str, &str, IconData, f64); 3] = [
    ("Compte courant", "KBC, finit par 4471", lucide::LANDMARK_ICON, 48_320.40),
    ("Épargne", "KBC, finit par 9028", lucide::PIGGY_BANK_ICON, 30_000.0),
    ("Caisses", "Comptées hier soir, 4 magasins", lucide::COINS_ICON, 6_214.80),
];

/// Balance on each of the last eight Mondays, oldest first.
const PAST: [f64; 8] = [71_400.0, 84_900.0, 52_300.0, 61_750.0, 74_200.0, 88_100.0, 57_900.0, 72_650.0];

/// Sales expected for each of the next eight weeks.
const INCOME: [f64; 8] = [33_000.0, 29_000.0, 31_000.0, 35_000.0, 36_000.0, 37_000.0, 36_000.0, 37_000.0];
/// Flour on contract, energy and card fees, every week.
const WEEKLY_COSTS: f64 = 9_800.0;
/// Week, amount: wages twice and the quarterly VAT.
const LARGE_COSTS: [(usize, f64); 3] = [(1, 58_000.0), (3, 41_500.0), (5, 58_000.0)];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    ToApprove,
    Approved,
}

#[derive(Clone, Copy, PartialEq)]
struct Invoice {
    number: &'static str,
    supplier: &'static str,
    purpose: &'static str,
    due: Date,
    postponed: bool,
    amount: f64,
    status: Status,
}

/// Number, supplier, purpose, days until it is due and amount.
const INVOICES: [(&str, &str, &str, i64, f64); 8] = [
    ("F-2291", "Boucquéau Froid", "Réparation chambre froide, Ixelles", -3, 1_840.00),
    ("26/1187", "Moulins de Statte", "Farine, décembre", 4, 8_420.50),
    ("INV-8834", "Beurrerie Olivier", "Beurre et crème", 9, 5_316.20),
    ("2026-441", "Garage Simonis", "Camionnette, entretien", 11, 1_275.00),
    ("A-50912", "Debic Emballage", "Boîtes et sachets", 17, 2_960.75),
    ("26/1203", "Moulins de Statte", "Farine, janvier", 18, 8_190.00),
    ("R-077", "Studio Papier", "Nouvelle enseigne, Uccle", 25, 4_650.00),
    ("INV-8901", "Beurrerie Olivier", "Beurre et crème", 33, 6_120.40),
];

/// Category, spent this month and monthly budget.
const SPENDING: [(&str, f64, f64); 5] = [
    ("Salaires", 58_000.0, 59_000.0),
    ("Ingrédients", 24_870.0, 22_000.0),
    ("Loyers", 11_200.0, 11_200.0),
    ("Énergie", 6_940.0, 8_500.0),
    ("Camionnettes et matériel", 3_115.0, 5_000.0),
];

fn invoices(today: Date) -> Vec<Invoice> {
    let invoice = |(number, supplier, purpose, days, amount)| Invoice {
        number,
        supplier,
        purpose,
        due: today.add_days(days),
        postponed: false,
        amount,
        status: Status::ToApprove,
    };
    INVOICES.map(invoice).to_vec()
}

fn available() -> f64 {
    ACCOUNTS.iter().map(|(.., balance)| balance).sum()
}

/// Balance at the end of each of the next eight weeks, invoices paid on their due date.
fn forecast(today: Date, invoices: &[Invoice]) -> [f64; 8] {
    let mut balance = available();
    std::array::from_fn(|week| {
        let (from, to) = (today.add_days(week as i64 * 7), today.add_days(week as i64 * 7 + 7));
        let large: f64 = LARGE_COSTS.iter().filter(|(at, _)| *at == week).map(|(_, amount)| amount).sum();
        // An overdue invoice is paid this week.
        let is_paid = |invoice: &&Invoice| invoice.due < to && (invoice.due >= from || week == 0);
        let paid: f64 = invoices.iter().filter(is_paid).map(|invoice| invoice.amount).sum();
        balance += INCOME[week] - WEEKLY_COSTS - large - paid;
        balance
    })
}

fn euros(value: f64, digits: u8) -> String {
    NumberFormat {
        minimum_fraction_digits: Some(digits),
        maximum_fraction_digits: Some(digits),
        ..NumberFormat::currency("EUR")
    }
    .format(value, LOCALE)
}

fn short(date: Date) -> String {
    date.format_in("d MMM", DATES)
}

#[component]
fn Balances() -> impl IntoView {
    let account = |(name, bank, icon, balance): (&'static str, &'static str, IconData, f64)| {
        view! {
            <li class="flex items-center gap-3 py-3">
                <Icon icon=icon class="text-muted-foreground size-5 shrink-0" />
                <div class="min-w-0 flex-1">
                    <p class="truncate text-sm font-medium">{name}</p>
                    <p class="text-muted-foreground truncate text-xs">{bank}</p>
                </div>
                <span class="text-sm tabular-nums">{euros(balance, 2)}</span>
            </li>
        }
    };
    view! {
        <section aria-label="Soldes">
            <p class="text-muted-foreground text-sm">"Disponible aujourd'hui"</p>
            <p class="cn-font-heading mt-1 text-4xl font-semibold tracking-tight tabular-nums">{euros(available(), 2)}</p>
            <ul class="mt-5 divide-y border-y">{ACCOUNTS.map(account).collect_view()}</ul>
        </section>
    }
}

fn chart_config() -> ChartConfig {
    ChartConfig::new()
        .entry("past", ChartEntry::new("Solde").theme("#1d4e89", "#7aa7d9"))
        .entry("forecast", ChartEntry::new("Prévision").theme("#5b87ba", "#5580ad"))
        .entry("floor", ChartEntry::new("Minimum à garder").color("var(--muted-foreground)"))
}

#[component]
fn Forecast(today: Signal<Date>, invoices: RwSignal<Vec<Invoice>>) -> impl IntoView {
    let weeks = Memo::new(move |_| forecast(today.get(), &invoices.read()));
    let lowest = Memo::new(move |_| {
        let weeks = weeks.get();
        let (week, amount) = weeks.into_iter().enumerate().min_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or_default();
        (today.get().add_days(week as i64 * 7 + 7), amount)
    });
    let short_of_cash = Memo::new(move |_| lowest.get().1 < FLOOR);
    let rows = Signal::derive(move || {
        let (today, monday) = (today.get(), today.get().start_of_week(WEEK_START));
        let row = |date: Date, past: Option<f64>, forecast: Option<f64>| {
            ChartRow::new([
                ("week", ChartValue::from(short(date))),
                ("past", past.into()),
                ("forecast", forecast.into()),
                ("floor", FLOOR.into()),
            ])
        };
        let past = PAST.into_iter().enumerate();
        let past = past.map(|(index, amount)| row(monday.add_days(index as i64 * 7 - 49), Some(amount), None));
        // Today belongs to both lines, so that they meet.
        let now = row(today, Some(available()), Some(available()));
        let next = weeks.get().into_iter().enumerate();
        let next = next.map(|(index, amount)| row(today.add_days(index as i64 * 7 + 7), None, Some(amount)));
        past.chain([now]).chain(next).collect::<Vec<_>>()
    });
    let amount = |item: ChartTooltipItem| {
        let label = chart_config().label(&item.name).unwrap_or_default().to_string();
        let color = format!("background:var(--color-{})", item.name);
        let value = item.value.number().map(|value| euros(value, 0));
        view! {
            <span class="my-auto h-0.5 w-3 shrink-0 rounded-full" style=color />
            <span class="text-muted-foreground flex-1">{label}</span>
            <span class="text-foreground ms-3 font-medium tabular-nums">{value}</span>
        }
    };
    // The file holds what the chart shows, for a spreadsheet.
    let csv = move || {
        let lines = weeks.get().into_iter().enumerate();
        let lines = lines.map(|(week, amount)| format!("{},{amount:.2}", today.get().add_days(week as i64 * 7 + 7)));
        let lines = lines.collect::<Vec<_>>().join("%0A");
        format!("data:text/csv;charset=utf-8,date,balance%0A{lines}")
    };
    let export = button_variants(Some(ButtonVariant::Outline), Some(ButtonSize::Sm));
    view! {
        <Card>
            <CardHeader>
                <CardTitle>"Huit prochaines semaines"</CardTitle>
                <CardDescription>
                    <span class=move || if short_of_cash.get() { "text-destructive font-medium" } else { "" }>
                        {move || {
                            let (date, amount) = lowest.get();
                            format!("Point le plus bas : {} le {}", euros(amount, 0), short(date))
                        }}
                    </span>
                    {move || {
                        if short_of_cash.get() {
                            format!(", sous les {} à garder. Reportez des factures à payer d'ici là.", euros(FLOOR, 0))
                        } else {
                            format!(", au-dessus des {} à garder.", euros(FLOOR, 0))
                        }
                    }}
                </CardDescription>
                <CardAction>
                    <a href=csv download="prevision.csv" class=export>
                        <Icon icon=lucide::DOWNLOAD_ICON />
                        "CSV"
                    </a>
                </CardAction>
            </CardHeader>
            <CardContent>
                <ChartContainer config=chart_config() class="aspect-auto h-64 w-full">
                    <ComposedChart data=rows margin=ChartMargin::new(8.0, 8.0, 0.0, 0.0)>
                        <CartesianGrid vertical=false />
                        <XAxis data_key="week" tick_line=false axis_line=false tick_margin=8.0 min_tick_gap=28.0 />
                        <YAxis
                            tick_line=false
                            axis_line=false
                            width=64.0
                            tick_count=5
                            tick_formatter=|value: ChartValue| euros(value.number().unwrap_or_default(), 0)
                        />
                        <ChartTooltip>
                            <ChartTooltipContent class="min-w-48" formatter=amount />
                        </ChartTooltip>
                        <Area
                            data_key="past"
                            fill="var(--color-past)"
                            fill_opacity=0.1
                            stroke="var(--color-past)"
                            stroke_width=2.0
                        />
                        <Line
                            data_key="forecast"
                            stroke="var(--color-forecast)"
                            stroke_width=2.0
                            stroke_dasharray="2 5"
                            dot=ChartPaint::new().fill("var(--color-forecast)").stroke_dasharray("0")
                        />
                        <Line
                            data_key="floor"
                            stroke="var(--color-floor)"
                            stroke_width=1.5
                            stroke_dasharray="6 4"
                            dot=false
                        />
                        <ChartLegend>
                            <ChartLegendContent />
                        </ChartLegend>
                    </ComposedChart>
                </ChartContainer>
            </CardContent>
        </Card>
    }
}

fn invoice_columns(today: Signal<Date>) -> Vec<DataColumn<Invoice>> {
    vec![
        DataColumn::new("select", |invoice: &Invoice| invoice.number)
            .header_view(|_| view! { <DataGridTableRowSelectAll /> })
            .cell(|row| view! { <DataGridTableRowSelect row=row /> })
            .size(40.0)
            .sortable(false),
        DataColumn::new("supplier", |invoice: &Invoice| invoice.supplier)
            .header_view(|column| view! { <DataGridColumnHeader title="Fournisseur" column=column /> })
            .cell(|row| {
                let invoice = *row.original();
                view! {
                    <div class="min-w-0">
                        <div class="truncate font-medium">{invoice.supplier}</div>
                        <div class="text-muted-foreground truncate text-xs">
                            {format!("{}, {}", invoice.purpose, invoice.number)}
                        </div>
                    </div>
                }
            })
            .size(260.0),
        DataColumn::new("due", move |invoice: &Invoice| invoice.due.days_since(today.get_untracked()) as f64)
            .header_view(|column| view! { <DataGridColumnHeader title="Échéance" column=column /> })
            .cell(move |row| {
                let invoice = *row.original();
                let late = invoice.due < today.get_untracked();
                let note = match (late, invoice.postponed) {
                    (true, _) => Some("En retard"),
                    (_, true) => Some("Reportée"),
                    _ => None,
                };
                view! {
                    <div class=if late { "text-destructive" } else { "" }>
                        <div class="tabular-nums">{short(invoice.due)}</div>
                        {note.map(|note| view! { <div class="text-xs opacity-80">{note}</div> })}
                    </div>
                }
            })
            .size(100.0),
        DataColumn::new("amount", |invoice: &Invoice| invoice.amount)
            .header_view(|column| view! { <DataGridColumnHeader title="Montant" column=column /> })
            .cell(|row| view! { <span class="font-medium tabular-nums">{euros(row.original().amount, 2)}</span> })
            .size(110.0),
        DataColumn::new("status", |invoice: &Invoice| invoice.status == Status::Approved)
            .header_view(|column| view! { <DataGridColumnHeader title="Statut" column=column /> })
            .cell(|row| match row.original().status {
                Status::ToApprove => view! { <Badge variant=BadgeVariant::WarningLight>"À valider"</Badge> },
                Status::Approved => view! { <Badge variant=BadgeVariant::SuccessLight>"Validée"</Badge> },
            })
            .size(120.0),
    ]
}

#[component]
fn Invoices(today: Signal<Date>, invoices: RwSignal<Vec<Invoice>>) -> impl IntoView {
    let table = DataTable::builder(invoice_columns(today), invoices)
        .row_id(|invoice| invoice.number.to_string())
        .sorted_by(ColumnSort::asc("due"))
        .page_size(20)
        .build();
    let chosen = Memo::new(move |_| {
        let rows = table.selected_rows();
        (rows.len(), rows.iter().map(|row| row.original::<Invoice>().amount).sum::<f64>())
    });
    let change = move |change: fn(&mut Invoice)| {
        let selection = table.row_selection().get_untracked();
        invoices.update(|invoices| {
            invoices.iter_mut().filter(|invoice| selection.contains(invoice.number)).for_each(change);
        });
        table.row_selection().update(|selection| selection.clear());
    };
    let approve = move |_| {
        let (count, amount) = chosen.get_untracked();
        let before = invoices.get_untracked();
        change(|invoice| invoice.status = Status::Approved);
        let text = if count == 1 { "1 facture validée".to_string() } else { format!("{count} factures validées") };
        toast::success(text)
            .description(format!("{} quitteront le compte courant aux échéances.", euros(amount, 2)))
            .action("Annuler", move |_| invoices.set(before.clone()))
            .show();
    };
    let postpone = move |_| {
        change(|invoice| {
            invoice.due = invoice.due.add_days(DELAY);
            invoice.postponed = true;
        });
    };
    let none = Signal::derive(move || chosen.read().0 == 0);
    view! {
        <Card class="gap-0 overflow-hidden py-0">
            <CardHeader class="flex min-h-14 flex-wrap items-center gap-x-3 gap-y-2 border-b py-2.5">
                <h2 class="cn-font-heading me-auto text-base font-medium">"Factures à payer"</h2>
                <span class="text-muted-foreground text-sm tabular-nums" aria-live="polite">
                    {move || {
                        let (count, amount) = chosen.get();
                        if count == 0 {
                            let total: f64 = invoices.read().iter().map(|invoice| invoice.amount).sum();
                            format!("{} au total", euros(total, 2))
                        } else {
                            format!("{count} choisies, {}", euros(amount, 2))
                        }
                    }}
                </span>
                <div class="flex gap-2">
                    <Button size=ButtonSize::Sm variant=ButtonVariant::Outline disabled=none on:click=postpone>
                        {format!("Payer {DELAY} jours plus tard")}
                    </Button>
                    <Button size=ButtonSize::Sm disabled=none on:click=approve>
                        "Valider"
                    </Button>
                </div>
            </CardHeader>
            <DataGrid table=table record_count=Signal::derive(move || invoices.read().len()) i18n=&GRID>
                <DataGridScrollArea>
                    <DataGridTable />
                </DataGridScrollArea>
            </DataGrid>
        </Card>
    }
}

#[component]
fn Spending(today: Signal<Date>) -> impl IntoView {
    let category = |(category, spent, budget): (&'static str, f64, f64)| {
        let over = spent > budget;
        let bar = if over { "[&_[data-slot=progress-indicator]]:bg-destructive gap-1.5" } else { "gap-1.5" };
        let note = if over {
            format!("{} de trop", euros(spent - budget, 0))
        } else if spent < budget {
            format!("Reste {}", euros(budget - spent, 0))
        } else {
            "Budget atteint".to_string()
        };
        view! {
            <div>
                <Progress value=(spent / budget * 100.0).min(100.0) class=bar>
                    <ProgressLabel class="font-normal">{category}</ProgressLabel>
                    <span class="ms-auto text-sm font-medium tabular-nums">{euros(spent, 0)}</span>
                </Progress>
                <p class=if over {
                    "text-destructive mt-1.5 text-xs"
                } else {
                    "text-muted-foreground mt-1.5 text-xs"
                }>{note}</p>
            </div>
        }
    };
    view! {
        <Card>
            <CardHeader>
                <CardTitle>"Dépenses et budget"</CardTitle>
                <CardDescription>{move || today.get().format_in("MMMM yyyy", DATES)}</CardDescription>
            </CardHeader>
            <CardContent class="space-y-4">{SPENDING.map(category).collect_view()}</CardContent>
        </Card>
    }
}

#[component]
pub fn Treasury() -> impl IntoView {
    let today = use_today();
    let invoices = RwSignal::new(invoices(today.get_untracked()));
    view! {
        <div class="bg-muted/30 min-h-svh">
            <div class="mx-auto max-w-7xl space-y-6 px-4 py-6 lg:px-8 lg:py-8">
                <header class="flex flex-wrap items-baseline justify-between gap-x-4">
                    <h1 class="cn-font-heading text-base font-semibold">"Maison Lemaire, trésorerie"</h1>
                    <p class="text-muted-foreground text-sm">{move || today.get().format_in("EEEE d MMMM", DATES)}</p>
                </header>
                <div class="grid grid-cols-1 items-start gap-6 lg:grid-cols-[18rem_minmax(0,1fr)] lg:gap-8">
                    <Balances />
                    <Forecast today=today invoices=invoices />
                </div>
                <div class="grid grid-cols-1 items-start gap-6 lg:grid-cols-[minmax(0,1fr)_18rem] lg:gap-8">
                    <Invoices today=today invoices=invoices />
                    <Spending today=today />
                </div>
            </div>
        </div>
        <Toaster position=ToastPosition::BottomRight />
    }
}
