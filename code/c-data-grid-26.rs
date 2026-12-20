use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[derive(Clone, Copy, PartialEq)]
struct User {
    id: &'static str,
    name: &'static str,
    avatar: &'static str,
    status: &'static str,
    balance: f64,
    transactions: u32,
}

const USERS: [User; 10] = [
    User {
        id: "1",
        name: "Alex Johnson",
        avatar: "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80",
        status: "Active",
        balance: 5143.03,
        transactions: 48,
    },
    User {
        id: "2",
        name: "Sarah Chen",
        avatar: "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
        status: "Inactive",
        balance: 4321.87,
        transactions: 31,
    },
    User {
        id: "3",
        name: "Michael Rodriguez",
        avatar: "https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80",
        status: "Blocked",
        balance: 7654.98,
        transactions: 67,
    },
    User {
        id: "4",
        name: "Emma Wilson",
        avatar: "https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80",
        status: "Inactive",
        balance: 3456.45,
        transactions: 22,
    },
    User {
        id: "5",
        name: "David Kim",
        avatar: "https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80",
        status: "Active",
        balance: 9876.54,
        transactions: 93,
    },
    User {
        id: "6",
        name: "Aron Thompson",
        avatar: "https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80",
        status: "Pending",
        balance: 6214.22,
        transactions: 55,
    },
    User {
        id: "7",
        name: "James Brown",
        avatar: "https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80",
        status: "Inactive",
        balance: 5321.77,
        transactions: 40,
    },
    User {
        id: "8",
        name: "Maria Garcia",
        avatar: "https://images.unsplash.com/photo-1620075225255-8c2051b6c015?w=96&h=96&dpr=2&q=80",
        status: "Blocked",
        balance: 8452.39,
        transactions: 74,
    },
    User {
        id: "9",
        name: "Nick Johnson",
        avatar: "https://images.unsplash.com/photo-1485206412256-701ccc5b93ca?w=96&h=96&dpr=2&q=80",
        status: "Pending",
        balance: 7345.1,
        transactions: 61,
    },
    User {
        id: "10",
        name: "Liam Thompson",
        avatar: "https://images.unsplash.com/photo-1542595913-85d69b0edbaf?w=96&h=96&dpr=2&q=80",
        status: "Inactive",
        balance: 5214.88,
        transactions: 37,
    },
];

fn initials(name: &str) -> String {
    name.split(' ').filter_map(|word| word.chars().next()).collect()
}

fn money(amount: f64) -> String {
    let format = NumberFormat { minimum_fraction_digits: Some(2), ..Default::default() };
    format!("${}", format.format(amount, "en-US"))
}

#[component]
pub fn CDataGrid26() -> impl IntoView {
    let columns = vec![
        DataColumn::new("name", |user: &User| user.name)
            .header_view(|column| view! { <DataGridColumnHeader title="User" visibility=true column=column /> })
            .cell(|row| {
                let user = *row.original();
                view! {
                    <div class="flex items-center gap-3">
                        <Avatar class="size-8">
                            <AvatarImage src=user.avatar alt=user.name />
                            <AvatarFallback>{initials(user.name)}</AvatarFallback>
                        </Avatar>
                        <div class="text-foreground font-medium">{user.name}</div>
                    </div>
                }
            })
            .min_size(200.0)
            .hideable(false)
            .auto_size(),
        DataColumn::new("status", |user: &User| user.status)
            .header_view(|column| view! { <DataGridColumnHeader title="Status" visibility=true column=column /> })
            .cell(|row| {
                let (variant, label) = match row.original().status {
                    "Active" => (BadgeVariant::SuccessOutline, "Active"),
                    "Blocked" => (BadgeVariant::DestructiveOutline, "Blocked"),
                    "Inactive" => (BadgeVariant::InfoOutline, "Inactive"),
                    _ => (BadgeVariant::WarningOutline, "Pending"),
                };
                view! { <Badge variant=variant>{label}</Badge> }
            })
            .size(150.0),
        DataColumn::new("balance", |user: &User| user.balance)
            .header_view(|column| view! { <DataGridColumnHeader title="Balance" visibility=true column=column /> })
            .cell(|row| {
                let user = *row.original();
                view! { <div class="text-foreground font-medium tabular-nums">{money(user.balance)}</div> }
            })
            .size(150.0),
        DataColumn::new("transactions", |user: &User| user.transactions)
            .header_view(|column| view! { <DataGridColumnHeader title="Transactions" visibility=true column=column /> })
            .cell(|row| {
                let user = *row.original();
                view! { <div class="text-foreground font-medium tabular-nums">{user.transactions}</div> }
            })
            .size(150.0),
    ];
    let table = DataTable::builder(columns, USERS.to_vec())
        .row_id(|user| user.id.to_string())
        .page_size(5)
        .sorted_by(ColumnSort::asc("name"))
        .build();
    let balances = USERS.map(|user| user.balance);
    let lowest = balances.into_iter().fold(f64::INFINITY, f64::min);
    let highest = balances.into_iter().fold(0.0, f64::max);
    let average = balances.iter().sum::<f64>() / balances.len() as f64;
    let transactions = USERS.map(|user| user.transactions);
    let fewest = transactions.into_iter().min().unwrap_or_default();
    let most = transactions.into_iter().max().unwrap_or_default();
    let average_count = (f64::from(transactions.iter().sum::<u32>()) / transactions.len() as f64).round();
    let footer = move || {
        view! {
            <DataGridTableFootRow>
                <DataGridTableFootRowCell col_span=2>
                    <div class="flex flex-col gap-0.5">
                        <span class="text-muted-foreground">"Summary"</span>
                        <span class="text-foreground font-medium">"Across all members"</span>
                        <span class="text-muted-foreground tabular-nums">{USERS.len()} " members"</span>
                    </div>
                </DataGridTableFootRowCell>
                <DataGridTableFootRowCell>
                    <div class="flex flex-col gap-0.5">
                        <span class="text-muted-foreground">"Avg"</span>
                        <span class="tabular-nums">{money(average)}</span>
                        <span class="text-muted-foreground tabular-nums">
                            {money(lowest)} " - " {money(highest)}
                        </span>
                    </div>
                </DataGridTableFootRowCell>
                <DataGridTableFootRowCell>
                    <div class="flex flex-col gap-0.5">
                        <span class="text-muted-foreground">"Avg"</span>
                        <span class="tabular-nums">{average_count}</span>
                        <span class="text-muted-foreground tabular-nums">{fewest} " - " {most}</span>
                    </div>
                </DataGridTableFootRowCell>
            </DataGridTableFootRow>
        }
    };
    view! {
        <DataGrid
            table=table
            record_count=USERS.len()
            layout=DataGridLayout { columns_pinnable: true, columns_resizable: true, columns_visibility: true, ..Default::default() }
        >
            <Card class="w-full gap-0 p-0">
                <CardHeader class="flex items-center justify-between gap-3 px-4 py-2">
                    <CardTitle class="text-sm font-medium">"Column Aggregates"</CardTitle>
                    <CardAction>
                        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>
                            <Icon icon=lucide::DOWNLOAD_ICON />
                            "Export"
                        </Button>
                    </CardAction>
                </CardHeader>
                <CardContent class="border-y px-0">
                    <DataGridScrollArea>
                        <DataGridTable footer_content=footer />
                    </DataGridScrollArea>
                </CardContent>
                <CardFooter class="border-none bg-transparent! px-3.5 py-2">
                    <DataGridPagination />
                </CardFooter>
            </Card>
        </DataGrid>
    }
}
