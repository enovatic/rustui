use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;
use std::time::Duration;

const AVATARS: [&str; 6] = [
    "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80",
    "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
    "https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80",
    "https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80",
    "https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80",
    "https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80",
];

const NAMES: [&str; 10] = [
    "Alex Johnson",
    "Sarah Chen",
    "Michael Rodriguez",
    "Emma Wilson",
    "David Kim",
    "Aron Thompson",
    "James Brown",
    "Maria Garcia",
    "Nick Johnson",
    "Liam Thompson",
];

const COMPANIES: [&str; 10] = ["Apple", "OpenAI", "Meta", "Tesla", "SAP", "Keenthemes", "BBVA", "Sony", "LVMH", "ENI"];

const STATUSES: [&str; 3] = ["Active", "Inactive", "Pending"];

#[derive(Clone, PartialEq)]
struct User {
    id: usize,
    name: &'static str,
    avatar: &'static str,
    email: String,
    company: &'static str,
    status: &'static str,
    balance: f64,
}

/// What a real application sends to its server.
#[derive(Clone, PartialEq)]
struct Query {
    page: Pagination,
    sort: Option<ColumnSort>,
    search: String,
    status: String,
}

/// The same 487 users at every call.
fn records() -> impl Iterator<Item = User> {
    (0..487).map(|index| {
        let name = NAMES[index % NAMES.len()];
        User {
            id: index + 1,
            name,
            avatar: AVATARS[index % AVATARS.len()],
            email: format!("{}{}@company.com", name.to_lowercase().replace(' ', "."), index + 1),
            company: COMPANIES[index * 3 % COMPANIES.len()],
            status: STATUSES[index % STATUSES.len()],
            balance: ((1000.0 + (index as f64 * 137.17) % 9000.0) * 100.0).round() / 100.0,
        }
    })
}

/// Stands for the server: filters, sorts, counts, then keeps one page. Returns its rows and the total.
fn answer(query: &Query) -> (Vec<User>, usize) {
    let search = query.search.to_lowercase();
    let found = |text: &str| text.to_lowercase().contains(&search);
    let mut rows: Vec<User> = records()
        .filter(|user| query.status == "all" || user.status == query.status)
        .filter(|user| found(user.name) || found(&user.email) || found(user.company))
        .collect();
    if let Some(sort) = &query.sort {
        rows.sort_by(|a, b| {
            let order = match sort.id.as_str() {
                "name" => a.name.cmp(b.name),
                "company" => a.company.to_lowercase().cmp(&b.company.to_lowercase()),
                "status" => a.status.cmp(b.status),
                _ => a.balance.total_cmp(&b.balance),
            };
            if sort.desc { order.reverse() } else { order }
        });
    }
    let total = rows.len();
    let Pagination { page, size } = query.page;
    (rows.into_iter().skip(page * size).take(size).collect(), total)
}

fn initials(name: &str) -> String {
    name.split(' ').filter_map(|word| word.chars().next()).collect()
}

fn money(amount: f64) -> String {
    let format = NumberFormat { minimum_fraction_digits: Some(2), ..Default::default() };
    format.format(amount, "en-US")
}

fn columns() -> Vec<DataColumn<User>> {
    vec![
        DataColumn::new("name", |user: &User| user.name)
            .header_view(|column| view! { <DataGridColumnHeader title="User" column=column /> })
            .cell(|row| {
                let user = row.original().clone();
                view! {
                    <div class="flex items-center gap-3">
                        <Avatar class="size-7">
                            <AvatarImage src=user.avatar alt=user.name />
                            <AvatarFallback>{initials(user.name)}</AvatarFallback>
                        </Avatar>
                        <div>
                            <div class="text-foreground font-medium">{user.name}</div>
                            <div class="text-muted-foreground text-xs">{user.email}</div>
                        </div>
                    </div>
                }
            })
            .min_size(220.0)
            .auto_size()
            .skeleton(|| {
                view! {
                    <div class="flex items-center gap-3">
                        <Skeleton class="size-7 rounded-full" />
                        <div class="space-y-1.5">
                            <Skeleton class="h-3.5 w-24" />
                            <Skeleton class="h-3 w-36" />
                        </div>
                    </div>
                }
            }),
        DataColumn::new("company", |user: &User| user.company)
            .header_view(|column| view! { <DataGridColumnHeader title="Company" column=column /> })
            .cell(|row| view! { <span class="text-foreground">{row.original().company}</span> })
            .size(130.0)
            .skeleton(|| view! { <Skeleton class="h-4 w-20" /> }),
        DataColumn::new("status", |user: &User| user.status)
            .header_view(|column| view! { <DataGridColumnHeader title="Status" column=column /> })
            .cell(|row| {
                let status = row.original().status;
                let variant = match status {
                    "Active" => BadgeVariant::SuccessOutline,
                    "Inactive" => BadgeVariant::InfoOutline,
                    _ => BadgeVariant::WarningOutline,
                };
                view! { <Badge variant=variant>{status}</Badge> }
            })
            .size(120.0)
            .skeleton(|| view! { <Skeleton class="h-5 w-16" /> }),
        DataColumn::new("balance", |user: &User| user.balance)
            .header_view(|column| view! { <DataGridColumnHeader title="Balance" column=column /> })
            .cell(|row| view! { <span class="tabular-nums">"$"{money(row.original().balance)}</span> })
            .size(140.0)
            .skeleton(|| view! { <Skeleton class="h-4 w-24" /> }),
    ]
}

#[component]
pub fn CDataGrid34() -> impl IntoView {
    let (rows, set_rows) = signal(Vec::new());
    let (total, set_total) = signal(0);
    let (is_loading, set_loading) = signal(true);
    let typed = RwSignal::new(String::new());
    let search = RwSignal::new(String::new());
    let status = RwSignal::new("all".to_string());
    // Paging and sorting are the work of the server. The total gives the number of pages.
    let table = DataTable::builder(columns(), rows)
        .row_id(|user| user.id.to_string())
        .page_size(5)
        .manual_pagination()
        .manual_sorting()
        .row_count(total)
        .build();

    // One query once typing stops. The old page has no meaning for the new results.
    Effect::watch(
        move || typed.get().trim().to_string(),
        move |text, _, _| {
            let text = text.clone();
            let timer = set_timeout_with_handle(
                move || {
                    search.set(text);
                    table.set_page(0);
                },
                Duration::from_millis(350),
            );
            on_cleanup(move || _ = timer.map(|timer| timer.clear()));
        },
        false,
    );

    let query = Memo::new(move |_| Query {
        page: table.pagination().get(),
        sort: table.sorting().with(|sorting| sorting.first().cloned()),
        search: search.get(),
        status: status.get(),
    });
    // A newer query cancels the answer to the previous one.
    Effect::new(move || {
        let query = query.get();
        set_loading.set(true);
        let timer = set_timeout_with_handle(
            move || {
                let (rows, total) = answer(&query);
                set_rows.set(rows);
                set_total.set(total);
                set_loading.set(false);
            },
            Duration::from_millis(500),
        );
        on_cleanup(move || _ = timer.map(|timer| timer.clear()));
    });

    let has_filters = move || !typed.read().trim().is_empty() || *status.read() != "all";
    let clear = move |_| {
        typed.set(String::new());
        search.set(String::new());
        status.set("all".to_string());
        table.set_page(0);
    };
    view! {
        <DataGrid
            table=table
            record_count=total
            is_loading=is_loading
            layout=DataGridLayout { columns_resizable: true, ..Default::default() }
        >
            <Card class="w-full gap-3 py-3.5">
                <CardHeader class="items-center px-3.5">
                    <CardTitle class="flex items-center gap-2">
                        "Users"
                        <Badge variant=BadgeVariant::Secondary size=BadgeSize::Sm class="tabular-nums">{total}</Badge>
                    </CardTitle>
                    <CardAction class="flex flex-wrap items-center justify-end gap-2">
                        <Input
                            attr:value=move || typed.get()
                            prop:value=move || typed.get()
                            on:input=move |ev| typed.set(event_target_value(&ev))
                            attr:aria-label="Search users"
                            attr:placeholder="Search name, email, company..."
                            class="w-56"
                        />
                        <Select
                            items=[
                                ("all", "All statuses"),
                                ("Active", "Active"),
                                ("Inactive", "Inactive"),
                                ("Pending", "Pending"),
                            ]
                            value=status
                            on_value_change=move |chosen: String| {
                                status.set(chosen);
                                table.set_page(0);
                            }
                        >
                            <SelectTrigger class="w-32" attr:aria-label="Filter by status">
                                <SelectValue placeholder="Status" />
                            </SelectTrigger>
                            <SelectContent>
                                <SelectItem value="all">"All statuses"</SelectItem>
                                <SelectItem value="Active">"Active"</SelectItem>
                                <SelectItem value="Inactive">"Inactive"</SelectItem>
                                <SelectItem value="Pending">"Pending"</SelectItem>
                            </SelectContent>
                        </Select>
                        {move || {
                            has_filters().then(|| {
                                view! {
                                    <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm on:click=clear>
                                        <Icon icon=lucide::XICON class="size-4" />
                                        "Clear"
                                    </Button>
                                }
                            })
                        }}
                    </CardAction>
                </CardHeader>
                <CardContent class="border-t p-0">
                    <DataGridScrollArea>
                        <DataGridTable />
                    </DataGridScrollArea>
                </CardContent>
                <CardFooter class="border-none bg-transparent! px-3.5 py-0">
                    <DataGridPagination />
                </CardFooter>
            </Card>
        </DataGrid>
    }
}
