//! Online store: sales against last year, orders to ship, channels and stock to reorder.

use leptos::prelude::*;
use rustui::date::{Date, DateLocale, locale, use_today};
use rustui::icons::{IconData, lucide};
use rustui::*;

const LOCALE: &str = "fr-FR";
static DATES: &DateLocale = &locale::FR;

static GRID: DataGridI18n = DataGridI18n {
    sort_ascending: "Croissant",
    sort_descending: "Décroissant",
    empty: "Aucune commande ne correspond à cette recherche",
    rows_per_page: "Lignes par page",
    pagination_info: |from, to, count| format!("{from}–{to} sur {count}"),
    previous_page: "Page précédente",
    next_page: "Page suivante",
    ..DEFAULT_DATA_GRID_I18N
};

/// Label, icon and whether this is the current page.
const NAV: [(&str, IconData, bool); 6] = [
    ("Ventes", lucide::CHART_LINE_ICON, true),
    ("Commandes", lucide::PACKAGE_ICON, false),
    ("Produits", lucide::TAGS_ICON, false),
    ("Clients", lucide::USERS_ICON, false),
    ("Remises", lucide::PERCENT_ICON, false),
    ("Réglages", lucide::SETTINGS_ICON, false),
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Metric {
    Revenue,
    Orders,
    Basket,
    Returns,
}

const METRICS: [Metric; 4] = [Metric::Revenue, Metric::Orders, Metric::Basket, Metric::Returns];

impl Metric {
    fn label(self) -> &'static str {
        match self {
            Self::Revenue => "Chiffre d'affaires",
            Self::Orders => "Commandes",
            Self::Basket => "Panier moyen",
            Self::Returns => "Taux de retour",
        }
    }

    /// A falling return rate is good news.
    fn improved(self, change: f64) -> bool {
        (change >= 0.0) != (self == Self::Returns)
    }

    fn of(self, day: &Day) -> f64 {
        match self {
            Self::Revenue => day.revenue,
            Self::Orders => day.orders,
            Self::Basket => day.revenue / day.orders.max(1.0),
            Self::Returns => day.returned / day.orders.max(1.0),
        }
    }

    fn write(self, value: f64) -> String {
        match self {
            Self::Revenue => euros(value, 0),
            Self::Orders => NumberFormat::default().format(value.round(), LOCALE),
            Self::Basket => euros(value, 2),
            Self::Returns => percent(value, 1),
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
struct Day {
    revenue: f64,
    orders: f64,
    returned: f64,
}

impl std::iter::Sum for Day {
    fn sum<I: Iterator<Item = Self>>(days: I) -> Self {
        days.fold(Self::default(), |total, day| Self {
            revenue: total.revenue + day.revenue,
            orders: total.orders + day.orders,
            returned: total.returned + day.returned,
        })
    }
}

/// Sample figures: the same day always gives the same numbers. Replace with a query on your orders.
fn sales_on(date: Date) -> Day {
    let seed = f64::from(date.year() * 372) + f64::from(date.month() * 31 + date.day());
    let noise = |salt: f64| ((seed * 12.9898 + salt).sin() * 43_758.547).rem_euclid(1.0);
    // Quiet Sundays, busy Thursdays, a peak before Christmas.
    let week = [0.72, 0.95, 1.0, 1.06, 1.22, 1.14, 0.9][date.weekday() as usize];
    let season = [0.86, 0.84, 0.9, 0.93, 0.98, 0.92, 0.85, 0.83, 0.97, 1.04, 1.24, 1.42][date.month() as usize - 1];
    let growth = 1.0 + f64::from(date.year() - 2024) * 0.11;
    let orders = (46.0 * week * season * growth * (0.86 + 0.28 * noise(1.0))).round();
    let returned = (orders * (0.03 + 0.035 * noise(3.0))).round();
    Day { orders, revenue: orders * (58.0 + 11.0 * noise(2.0)), returned }
}

fn euros(value: f64, digits: u8) -> String {
    NumberFormat {
        minimum_fraction_digits: Some(digits),
        maximum_fraction_digits: Some(digits),
        ..NumberFormat::currency("EUR")
    }
    .format(value, LOCALE)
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    ToShip,
    Shipped,
    Delivered,
    Refunded,
}

impl Status {
    fn label(self) -> &'static str {
        match self {
            Self::ToShip => "À expédier",
            Self::Shipped => "Expédiée",
            Self::Delivered => "Livrée",
            Self::Refunded => "Remboursée",
        }
    }

    fn badge(self) -> BadgeVariant {
        match self {
            Self::ToShip => BadgeVariant::WarningLight,
            Self::Shipped => BadgeVariant::InfoLight,
            Self::Delivered => BadgeVariant::SuccessLight,
            Self::Refunded => BadgeVariant::Outline,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Order {
    number: u32,
    customer: &'static str,
    city: &'static str,
    /// Days since the order was placed.
    age: i64,
    /// Product and quantity.
    lines: &'static [(usize, u32)],
    status: Status,
}

impl Order {
    fn total(&self) -> f64 {
        self.lines.iter().map(|(product, quantity)| PRODUCTS[*product].price * f64::from(*quantity)).sum()
    }

    fn contains(&self, search: &str) -> bool {
        let search = search.trim().to_lowercase();
        format!("#{} {} {}", self.number, self.customer, self.city).to_lowercase().contains(&search)
    }
}

struct Product {
    name: &'static str,
    price: f64,
    stock: u32,
    /// Units sold per week, which tells how long the stock lasts.
    weekly: u32,
}

const PRODUCTS: [Product; 8] = [
    Product { name: "Mug en grès, 35 cl", price: 24.0, stock: 41, weekly: 96 },
    Product { name: "Saladier, 28 cm", price: 68.0, stock: 12, weekly: 19 },
    Product { name: "Assiette plate, sable", price: 32.0, stock: 410, weekly: 74 },
    Product { name: "Serviettes en lin, lot de 4", price: 46.0, stock: 18, weekly: 33 },
    Product { name: "Planche en chêne", price: 59.0, stock: 133, weekly: 21 },
    Product { name: "Carafe en verre fumé", price: 39.0, stock: 9, weekly: 12 },
    Product { name: "Tasses à expresso, lot de 2", price: 28.0, stock: 260, weekly: 48 },
    Product { name: "Beurrier", price: 36.0, stock: 87, weekly: 15 },
];

#[rustfmt::skip]
const ORDERS: [Order; 14] = [
    Order { number: 4821, customer: "Ines Carvalho", city: "Lisbonne", age: 0, lines: &[(0, 4), (6, 1)], status: Status::ToShip },
    Order { number: 4820, customer: "Tom Verbeke", city: "Gand", age: 0, lines: &[(2, 6), (1, 1), (3, 1)], status: Status::ToShip },
    Order { number: 4819, customer: "Solveig Dahl", city: "Bergen", age: 0, lines: &[(4, 1)], status: Status::ToShip },
    Order { number: 4818, customer: "Marco Bellini", city: "Turin", age: 1, lines: &[(6, 2), (0, 2)], status: Status::ToShip },
    Order { number: 4817, customer: "Hannah Krüger", city: "Leipzig", age: 1, lines: &[(1, 2)], status: Status::Shipped },
    Order { number: 4816, customer: "Olivia Marsh", city: "Bristol", age: 1, lines: &[(5, 1), (0, 6)], status: Status::Shipped },
    Order { number: 4815, customer: "Yusuf Demir", city: "Rotterdam", age: 2, lines: &[(2, 4), (7, 1)], status: Status::Shipped },
    Order { number: 4814, customer: "Claire Aubert", city: "Nantes", age: 2, lines: &[(3, 2)], status: Status::Refunded },
    Order { number: 4813, customer: "Piotr Nowak", city: "Cracovie", age: 3, lines: &[(0, 2)], status: Status::Delivered },
    Order { number: 4812, customer: "Elena Rossi", city: "Bologne", age: 3, lines: &[(4, 1), (1, 1), (6, 1)], status: Status::Delivered },
    Order { number: 4811, customer: "Lars Holm", city: "Aarhus", age: 4, lines: &[(2, 8)], status: Status::Delivered },
    Order { number: 4810, customer: "Amara Okafor", city: "Dublin", age: 4, lines: &[(7, 1), (6, 1)], status: Status::Delivered },
    Order { number: 4809, customer: "Jonas Weber", city: "Cologne", age: 5, lines: &[(5, 2)], status: Status::Refunded },
    Order { number: 4808, customer: "Marta Vidal", city: "Valence", age: 6, lines: &[(0, 3), (3, 1)], status: Status::Delivered },
];

/// Channel and share of the revenue.
const CHANNELS: [(&str, f64); 5] = [
    ("Boutique en ligne", 0.47),
    ("Instagram", 0.21),
    ("Places de marché", 0.16),
    ("Lettre d'information", 0.11),
    ("Revendeurs", 0.05),
];

/// The tint of the chart, on the progress bars.
const BAR: &str =
    "gap-1.5 [&_[data-slot=progress-indicator]]:bg-[#00805f] dark:[&_[data-slot=progress-indicator]]:bg-[#1fb58f]";

const FIGURE: &str = "aria-pressed:bg-muted/60 hover:bg-muted/40 focus-visible:ring-ring/50 flex flex-col items-start gap-1 px-(--card-spacing) py-4 text-start outline-none transition-colors focus-visible:ring-3 focus-visible:ring-inset max-lg:odd:border-e max-lg:nth-[-n+2]:border-b lg:not-last:border-e";

fn chart_config() -> ChartConfig {
    ChartConfig::new()
        .entry("current", ChartEntry::new("Cette période").theme("#00805f", "#1fb58f"))
        .entry("previous", ChartEntry::new("Mêmes dates l'an dernier").color("var(--muted-foreground)"))
}

#[component]
fn Navigation(to_ship: Memo<usize>) -> impl IntoView {
    let entry = move |(label, icon, current): (&'static str, IconData, bool)| {
        view! {
            <SidebarMenuItem>
                <SidebarMenuButton tooltip=label is_active=current render=As::a().attr("href", "#")>
                    <Icon icon=icon />
                    <span>{label}</span>
                </SidebarMenuButton>
                {(label == "Commandes").then(|| view! { <SidebarMenuBadge>{move || to_ship.get()}</SidebarMenuBadge> })}
            </SidebarMenuItem>
        }
    };
    view! {
        <Sidebar collapsible=SidebarCollapsible::Icon>
            <SidebarHeader>
                <SidebarMenu>
                    <SidebarMenuItem>
                        <SidebarMenuButton size=SidebarMenuButtonSize::Lg render=As::a().attr("href", "#")>
                            <span class="bg-primary text-primary-foreground flex size-8 shrink-0 items-center justify-center rounded-lg">
                                <Icon icon=lucide::STORE_ICON class="size-4" />
                            </span>
                            <span class="grid min-w-0 leading-tight">
                                <span class="truncate text-sm font-medium">"Céramiques Halden"</span>
                                <span class="text-sidebar-foreground/70 truncate text-xs">"halden.example"</span>
                            </span>
                        </SidebarMenuButton>
                    </SidebarMenuItem>
                </SidebarMenu>
            </SidebarHeader>
            <SidebarContent>
                <SidebarGroup>
                    <SidebarMenu>{NAV.map(entry).collect_view()}</SidebarMenu>
                </SidebarGroup>
            </SidebarContent>
            <SidebarFooter>
                <SidebarMenu>
                    <SidebarMenuItem>
                        <SidebarMenuButton size=SidebarMenuButtonSize::Lg render=As::a().attr("href", "#")>
                            <Avatar>
                                <AvatarFallback>"FL"</AvatarFallback>
                            </Avatar>
                            <span class="grid min-w-0 leading-tight">
                                <span class="truncate text-sm font-medium">"Freya Lindqvist"</span>
                                <span class="text-sidebar-foreground/70 truncate text-xs">"Responsable de la boutique"</span>
                            </span>
                        </SidebarMenuButton>
                    </SidebarMenuItem>
                </SidebarMenu>
            </SidebarFooter>
        </Sidebar>
    }
}

/// Four figures that also choose what the chart draws.
#[component]
fn SalesPanel(days: RwSignal<i64>) -> impl IntoView {
    let today = use_today();
    let metric = RwSignal::new(Metric::Revenue);
    // Each day next to the same weekday a year earlier: comparing a Sunday with a Saturday would mean nothing.
    let series = Memo::new(move |_| {
        let last = today.get().add_days(-1);
        let dates = (0..days.get()).rev().map(|back| last.add_days(-back));
        dates.map(|date| (date, sales_on(date), sales_on(date.add_days(-364)))).collect::<Vec<_>>()
    });
    let totals = Memo::new(move |_| {
        let series = series.read();
        let now: Day = series.iter().map(|(_, now, _)| *now).sum();
        let before: Day = series.iter().map(|(_, _, before)| *before).sum();
        METRICS.map(|metric| (metric.of(&now), metric.of(&before)))
    });
    let rows = Signal::derive(move || {
        let metric = metric.get();
        let row = |(date, now, before): &(Date, Day, Day)| {
            ChartRow::new([
                ("day", ChartValue::from(date.format_in("d MMM", DATES))),
                ("current", metric.of(now).into()),
                ("previous", metric.of(before).into()),
            ])
        };
        series.read().iter().map(row).collect::<Vec<_>>()
    });
    let axis = move |value: ChartValue| {
        let value = value.number().unwrap_or_default();
        match metric.get() {
            Metric::Basket => euros(value, 0),
            Metric::Returns => percent(value, 1),
            metric => metric.write(value),
        }
    };
    let amount = move |item: ChartTooltipItem| {
        let label = chart_config().label(&item.name).unwrap_or_default().to_string();
        let color = format!("background:var(--color-{})", item.name);
        let value = metric.get_untracked().write(item.value.number().unwrap_or_default());
        view! {
            <span class="my-auto h-0.5 w-3 shrink-0 rounded-full" style=color />
            <span class="text-muted-foreground flex-1">{label}</span>
            <span class="text-foreground ms-3 font-medium tabular-nums">{value}</span>
        }
    };
    let figure = move |(index, choice): (usize, Metric)| {
        let value = move || choice.write(totals.read()[index].0);
        let change = Memo::new(move |_| {
            let (now, before) = totals.read()[index];
            now / before - 1.0
        });
        let arrow =
            Signal::derive(move || if change.get() >= 0.0 { lucide::ARROW_UP_ICON } else { lucide::ARROW_DOWN_ICON });
        let tone = Signal::derive(move || {
            let tone = if choice.improved(change.get()) { "text-success" } else { "text-destructive" };
            format!("size-3.5 {tone}")
        });
        view! {
            <button
                type="button"
                aria-pressed=move || (metric.get() == choice).to_string()
                on:click=move |_| metric.set(choice)
                class=FIGURE
            >
                <span class="text-muted-foreground text-sm">{choice.label()}</span>
                <span class="text-2xl font-semibold tracking-tight tabular-nums">{value}</span>
                <span class="text-muted-foreground flex items-center gap-1 text-xs tabular-nums">
                    <Icon icon=arrow class=tone />
                    {move || format!("{} sur un an", percent(change.get().abs(), 1))}
                </span>
            </button>
        }
    };
    view! {
        <Card class="gap-0 overflow-hidden py-0">
            <div role="group" aria-label="Chiffre montré dans le graphique" class="grid grid-cols-2 border-b lg:grid-cols-4">
                {METRICS.into_iter().enumerate().map(figure).collect_view()}
            </div>
            <CardContent class="pt-5 pb-4">
                <ChartContainer config=chart_config() class="aspect-auto h-64 w-full">
                    <ComposedChart data=rows margin=ChartMargin::new(8.0, 8.0, 0.0, 0.0)>
                        <CartesianGrid vertical=false />
                        <XAxis data_key="day" tick_line=false axis_line=false tick_margin=8.0 min_tick_gap=36.0 />
                        <YAxis tick_line=false axis_line=false width=60.0 tick_count=4 tick_formatter=axis />
                        <ChartTooltip>
                            <ChartTooltipContent class="min-w-52" formatter=amount />
                        </ChartTooltip>
                        <Line
                            data_key="previous"
                            stroke="var(--color-previous)"
                            stroke_width=1.5
                            stroke_dasharray="4 4"
                            curve=CurveType::Monotone
                            dot=false
                        />
                        <Area
                            data_key="current"
                            fill="var(--color-current)"
                            fill_opacity=0.1
                            stroke="var(--color-current)"
                            stroke_width=2.0
                            curve=CurveType::Monotone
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

fn placed(age: i64) -> String {
    match age {
        0 => "Aujourd'hui".to_string(),
        1 => "Hier".to_string(),
        days => format!("Il y a {days} jours"),
    }
}

fn order_columns() -> Vec<DataColumn<Order>> {
    vec![
        DataColumn::new("number", |order: &Order| f64::from(order.number))
            .header_view(|column| view! { <DataGridColumnHeader title="Commande" column=column /> })
            .cell(|row| view! { <span class="font-medium tabular-nums">{format!("#{}", row.original().number)}</span> })
            .size(115.0),
        DataColumn::new("customer", |order: &Order| order.customer)
            .header_view(|column| view! { <DataGridColumnHeader title="Client" column=column /> })
            .cell(|row| {
                let order = *row.original();
                view! {
                    <div class="min-w-0">
                        <div class="truncate">{order.customer}</div>
                        <div class="text-muted-foreground truncate text-xs">{order.city}</div>
                    </div>
                }
            })
            .size(190.0),
        DataColumn::new("age", |order: &Order| order.age as f64)
            .header_view(|column| view! { <DataGridColumnHeader title="Passée" column=column /> })
            .cell(|row| view! { <span class="text-muted-foreground">{placed(row.original().age)}</span> })
            .size(120.0),
        DataColumn::new("status", |order: &Order| order.status.label())
            .header_view(|column| view! { <DataGridColumnHeader title="Statut" column=column /> })
            .cell(|row| {
                let status = row.original().status;
                view! { <Badge variant=status.badge()>{status.label()}</Badge> }
            })
            .size(120.0),
        DataColumn::new("total", Order::total)
            .header_view(|column| view! { <DataGridColumnHeader title="Total" column=column /> })
            .cell(|row| view! { <span class="font-medium tabular-nums">{euros(row.original().total(), 2)}</span> })
            .size(110.0),
    ]
}

fn in_view(view: &str, order: &Order) -> bool {
    match view {
        "ship" => order.status == Status::ToShip,
        "done" => matches!(order.status, Status::Shipped | Status::Delivered),
        "refunded" => order.status == Status::Refunded,
        _ => true,
    }
}

#[component]
fn Orders(orders: RwSignal<Vec<Order>>, opened: RwSignal<Option<u32>>) -> impl IntoView {
    let search = RwSignal::new(String::new());
    let view = RwSignal::new("all".to_string());
    let found = Memo::new(move |_| {
        let (view, search, orders) = (view.read(), search.read(), orders.read());
        orders.iter().filter(|order| in_view(&view, order) && order.contains(&search)).copied().collect::<Vec<_>>()
    });
    let table =
        DataTable::builder(order_columns(), found).row_id(|order| order.number.to_string()).page_size(9).build();
    Effect::watch(move || (search.get(), view.get()), move |_, _, _| table.set_page(0), false);
    let count = move |key: &'static str| move || orders.read().iter().filter(|order| in_view(key, order)).count();
    let tab = move |(key, label): (&'static str, &'static str)| {
        view! {
            <TabsTrigger value=key>
                {label} <span class="text-muted-foreground text-xs tabular-nums">{count(key)}</span>
            </TabsTrigger>
        }
    };
    let views = [("all", "Tout"), ("ship", "À expédier"), ("done", "Envoyées"), ("refunded", "Remboursements")];
    view! {
        <Card class="gap-0 overflow-hidden py-0">
            <CardHeader class="flex flex-wrap items-center gap-3 border-b py-3">
                <h2 class="cn-font-heading me-auto text-base font-medium">"Commandes"</h2>
                <InputGroup class="w-full sm:w-56">
                    <InputGroupAddon align=InputGroupAddonAlign::InlineStart>
                        <Icon icon=lucide::SEARCH_ICON />
                    </InputGroupAddon>
                    <InputGroupInput
                        attr:r#type="search"
                        attr:aria-label="Chercher une commande"
                        attr:placeholder="Numéro, client, ville"
                        prop:value=move || search.get()
                        on:input=move |ev| search.set(event_target_value(&ev))
                    />
                </InputGroup>
                <Tabs value=view on_value_change=move |key| view.set(key) class="max-w-full overflow-x-auto overflow-y-hidden">
                    <TabsList>{views.map(tab).collect_view()}</TabsList>
                </Tabs>
            </CardHeader>
            <DataGrid
                table=table
                record_count=Signal::derive(move || found.read().len())
                i18n=&GRID
                on_row_click=move |row: GridRow| opened.set(row.id().parse().ok())
            >
                <DataGridScrollArea>
                    <DataGridTable />
                </DataGridScrollArea>
                <CardFooter class="border-t py-2.5">
                    <DataGridPagination sizes=vec![9, 18] />
                </CardFooter>
            </DataGrid>
        </Card>
    }
}

#[component]
fn OrderLine(product: &'static Product, quantity: u32) -> impl IntoView {
    view! {
        <div class="flex items-baseline gap-3 py-2.5 text-sm">
            <dt class="min-w-0 flex-1">{product.name}</dt>
            <dd class="text-muted-foreground tabular-nums">{format!("{quantity} × {}", euros(product.price, 2))}</dd>
            <dd class="w-20 text-end font-medium tabular-nums">{euros(product.price * f64::from(quantity), 2)}</dd>
        </div>
    }
}

#[component]
fn OrderSheet(orders: RwSignal<Vec<Order>>, opened: RwSignal<Option<u32>>) -> impl IntoView {
    let today = use_today();
    // The last order stays readable while the panel slides away.
    let shown = Memo::new(move |previous: Option<&Option<Order>>| {
        let number = opened.get();
        let order = orders.read().iter().find(|order| Some(order.number) == number).copied();
        order.or_else(|| previous.copied().flatten())
    });
    let set = move |number: u32, status: Status| {
        orders.update(|orders| {
            orders.iter_mut().filter(|order| order.number == number).for_each(|order| order.status = status);
        });
    };
    let ship = move |number: u32| {
        set(number, Status::Shipped);
        toast::success(format!("Commande n° {number} marquée comme expédiée"))
            .action("Annuler", move |_| set(number, Status::ToShip))
            .show();
    };
    let detail = move |order: Order| {
        let placed_on = today.get().add_days(-order.age).format_in("d MMMM yyyy", DATES);
        let lines = order.lines.iter();
        let lines =
            lines.map(|(product, quantity)| view! { <OrderLine product=&PRODUCTS[*product] quantity=*quantity /> });
        view! {
            <SheetHeader>
                <div class="flex items-center gap-2">
                    <SheetTitle>{format!("Commande n° {}", order.number)}</SheetTitle>
                    <Badge variant=order.status.badge()>{order.status.label()}</Badge>
                </div>
                <SheetDescription>{format!("Passée le {placed_on} par {}", order.customer)}</SheetDescription>
            </SheetHeader>
            <div class="flex-1 overflow-y-auto px-4">
                <dl class="divide-y border-y">{lines.collect_view()}</dl>
                <div class="flex justify-between py-3 text-sm font-medium">
                    <span>"Total, livraison comprise"</span>
                    <span class="tabular-nums">{euros(order.total(), 2)}</span>
                </div>
            </div>
            <SheetFooter>
                {(order.status == Status::ToShip)
                    .then(|| {
                        view! {
                            <Button on:click=move |_| ship(order.number)>
                                <Icon icon=lucide::TRUCK_ICON />
                                "Marquer comme expédiée"
                            </Button>
                        }
                    })}
                <SheetClose render=button_as(ButtonVariant::Outline, ButtonSize::Default)>"Fermer"</SheetClose>
            </SheetFooter>
        }
    };
    let close = move |open: bool| {
        if !open {
            opened.set(None);
        }
    };
    view! {
        <Sheet open=Signal::derive(move || opened.read().is_some()) on_open_change=close>
            <SheetContent>{move || shown.get().map(detail)}</SheetContent>
        </Sheet>
    }
}

#[component]
fn Channels() -> impl IntoView {
    let channel = |(channel, share): (&'static str, f64)| {
        view! {
            <Progress value=share * 100.0 class=BAR>
                <ProgressLabel class="font-normal">{channel}</ProgressLabel>
                <span class="ms-auto text-sm font-medium tabular-nums">{percent(share, 0)}</span>
            </Progress>
        }
    };
    view! {
        <Card>
            <CardHeader>
                <CardTitle>"D'où viennent les ventes"</CardTitle>
                <CardDescription>"Part du chiffre d'affaires sur 30 jours"</CardDescription>
            </CardHeader>
            <CardContent class="space-y-3.5">{CHANNELS.map(channel).collect_view()}</CardContent>
        </Card>
    }
}

/// How long a supplier delivery takes.
const DELIVERY_DAYS: f64 = 14.0;

fn days_left(product: &Product) -> f64 {
    f64::from(product.stock) / f64::from(product.weekly) * 7.0
}

/// Products whose stock runs out before a supplier delivery, the most urgent first.
#[component]
fn Restock() -> impl IntoView {
    let ordered = RwSignal::new(Vec::<&str>::new());
    let mut low = PRODUCTS.iter().filter(|product| days_left(product) < DELIVERY_DAYS).collect::<Vec<_>>();
    low.sort_by(|a, b| days_left(a).total_cmp(&days_left(b)));
    let item = move |product: &'static Product| {
        // Two months of sales, rounded up to boxes of 12.
        let quantity = (product.weekly * 8).div_ceil(12) * 12;
        let done = Signal::derive(move || ordered.read().contains(&product.name));
        let order = move |_| {
            ordered.update(|ordered| ordered.push(product.name));
            toast::success(format!("{quantity} pièces commandées")).description(product.name).show();
        };
        view! {
            <li class="flex items-center gap-3 py-2.5">
                <div class="min-w-0 flex-1">
                    <p class="text-sm font-medium">{product.name}</p>
                    <p class="text-muted-foreground text-xs tabular-nums">
                        {format!("Reste {}, environ {} jours", product.stock, days_left(product).round())}
                    </p>
                </div>
                <Button size=ButtonSize::Sm variant=ButtonVariant::Outline disabled=done on:click=order>
                    {move || if done.get() { "Commandé".to_string() } else { format!("Commander {quantity}") }}
                    <span class="sr-only">{product.name}</span>
                </Button>
            </li>
        }
    };
    view! {
        <Card>
            <CardHeader>
                <CardTitle>"Stock bientôt épuisé"</CardTitle>
                <CardDescription>"Épuisé avant une livraison, qui prend 14 jours"</CardDescription>
            </CardHeader>
            <CardContent>
                <ul class="-my-2.5 divide-y">{low.into_iter().map(item).collect_view()}</ul>
            </CardContent>
        </Card>
    }
}

#[component]
pub fn Sales() -> impl IntoView {
    let days = RwSignal::new(30_i64);
    let orders = RwSignal::new(ORDERS.to_vec());
    let opened = RwSignal::new(None::<u32>);
    let to_ship = Memo::new(move |_| orders.read().iter().filter(|order| order.status == Status::ToShip).count());
    let choose = move |chosen: Vec<String>| {
        // A press on the current period would otherwise leave none selected.
        if let Some(chosen) = chosen.first().and_then(|days| days.parse().ok()) {
            days.set(chosen);
        }
    };
    view! {
        <SidebarProvider>
            <Navigation to_ship=to_ship />
            <SidebarInset class="min-w-0">
                <header class="flex flex-wrap items-center gap-x-3 gap-y-2 px-4 pt-4 lg:px-6">
                    <SidebarTrigger class="-ms-1" />
                    <h1 class="cn-font-heading me-auto text-xl font-semibold tracking-tight">"Ventes"</h1>
                    <ToggleGroup
                        variant=ToggleVariant::Outline
                        size=ToggleSize::Sm
                        value=Signal::derive(move || vec![days.get().to_string()])
                        on_value_change=choose
                        attr:aria-label="Période"
                    >
                        <ToggleGroupItem value="7">"7 jours"</ToggleGroupItem>
                        <ToggleGroupItem value="30">"30 jours"</ToggleGroupItem>
                        <ToggleGroupItem value="90">"90 jours"</ToggleGroupItem>
                    </ToggleGroup>
                </header>
                <div class="grid grid-cols-1 items-start gap-4 p-4 lg:gap-6 lg:px-6 xl:grid-cols-[minmax(0,1fr)_20rem]">
                    <div class="min-w-0 xl:col-span-2">
                        <SalesPanel days=days />
                    </div>
                    <div class="min-w-0">
                        <Orders orders=orders opened=opened />
                    </div>
                    <div class="grid min-w-0 gap-4 md:grid-cols-2 lg:gap-6 xl:grid-cols-1">
                        <Restock />
                        <Channels />
                    </div>
                </div>
            </SidebarInset>
            <OrderSheet orders=orders opened=opened />
        </SidebarProvider>
        <Toaster position=ToastPosition::BottomRight />
    }
}
