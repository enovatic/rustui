use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[derive(Clone, PartialEq)]
struct User {
    id: String,
    name: &'static str,
    avatar: &'static str,
    department: &'static str,
    status: &'static str,
    balance: f64,
}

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

const DEPARTMENTS: [&str; 8] =
    ["Engineering", "Marketing", "Design", "Sales", "Finance", "Operations", "Legal", "Support"];

const STATUSES: [&str; 3] = ["Active", "Inactive", "Pending"];
const ROWS: usize = 200;

fn initials(name: &str) -> String {
    name.split(' ').filter_map(|word| word.chars().next()).collect()
}

fn money(amount: f64) -> String {
    let format = NumberFormat { minimum_fraction_digits: Some(2), ..Default::default() };
    format.format(amount, "en-US")
}

/// Spreads the amounts without a random generator: the server and the browser must agree.
fn balance(index: usize) -> f64 {
    let part = (index * 7919 % 10007) as f64 / 10007.0;
    ((part * 9000.0 + 1000.0) * 100.0).round() / 100.0
}

fn user(index: usize) -> User {
    User {
        id: (index + 1).to_string(),
        name: NAMES[index % NAMES.len()],
        avatar: AVATARS[index % AVATARS.len()],
        department: DEPARTMENTS[index % DEPARTMENTS.len()],
        status: STATUSES[index % STATUSES.len()],
        balance: balance(index),
    }
}

#[component]
pub fn CDataGrid27() -> impl IntoView {
    let columns = vec![
        DataColumn::new("id", |user: &User| user.id.clone())
            .header_view(|column| view! { <DataGridColumnHeader title="#" column=column /> })
            .cell(|row| view! { <span class="text-muted-foreground tabular-nums">{row.original().id.clone()}</span> })
            .size(70.0)
            .sortable(false),
        DataColumn::new("name", |user: &User| user.name)
            .header_view(|column| view! { <DataGridColumnHeader title="User" column=column /> })
            .cell(|row| {
                let (name, avatar) = (row.original().name, row.original().avatar);
                view! {
                    <div class="flex items-center gap-3">
                        <Avatar class="size-7">
                            <AvatarImage src=avatar alt=name />
                            <AvatarFallback>{initials(name)}</AvatarFallback>
                        </Avatar>
                        <span class="text-foreground font-medium">{name}</span>
                    </div>
                }
            })
            .min_size(150.0)
            .auto_size(),
        DataColumn::new("department", |user: &User| user.department)
            .header_view(|column| view! { <DataGridColumnHeader title="Department" column=column /> })
            .size(150.0),
        DataColumn::new("status", |user: &User| user.status)
            .header_view(|column| view! { <DataGridColumnHeader title="Status" column=column /> })
            .cell(|row| match row.original().status {
                "Active" => view! { <Badge variant=BadgeVariant::SuccessOutline>"Active"</Badge> },
                "Inactive" => view! { <Badge variant=BadgeVariant::InfoOutline>"Inactive"</Badge> },
                _ => view! { <Badge variant=BadgeVariant::WarningOutline>"Pending"</Badge> },
            })
            .size(120.0),
        DataColumn::new("balance", |user: &User| user.balance)
            .header_view(|column| view! { <DataGridColumnHeader title="Balance" column=column /> })
            .cell(|row| view! { <span class="tabular-nums">"$"{money(row.original().balance)}</span> })
            .size(140.0),
    ];
    let users: Vec<User> = (0..ROWS).map(user).collect();
    // Every row is handed to the table at once, which then only renders the visible ones.
    let table = DataTable::builder(columns, users).row_id(|user| user.id.clone()).manual_pagination().build();
    view! {
        <DataGrid
            table=table
            record_count=ROWS
            layout=DataGridLayout { columns_resizable: true, header_sticky: true, ..Default::default() }
            classes=DataGridClasses {
                header_sticky: "sticky top-0 z-10 bg-muted/90 backdrop-blur-xs".into(),
                ..Default::default()
            }
        >
            <Card class="w-full gap-0 p-0">
                <CardHeader class="flex items-center justify-between gap-3 px-4 py-2">
                    <CardTitle class="text-sm font-medium">"Virtualized Directory"</CardTitle>
                    <CardAction>
                        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>
                            <Icon icon=lucide::REFRESH_CW_ICON />
                            "Refresh"
                        </Button>
                    </CardAction>
                </CardHeader>
                <CardContent class="border-t p-0">
                    <DataGridScrollArea class="h-[480px]">
                        <DataGridTableVirtual estimate_size=49.0 />
                    </DataGridScrollArea>
                </CardContent>
            </Card>
        </DataGrid>
    }
}
