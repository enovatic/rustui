use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq)]
struct User {
    id: &'static str,
    name: &'static str,
    avatar: &'static str,
    role: &'static str,
    status: &'static str,
    balance: f64,
}

const USERS: [User; 10] = [
    User {
        id: "1",
        name: "Alex Johnson",
        avatar: "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80",
        role: "CEO",
        status: "Active",
        balance: 5143.03,
    },
    User {
        id: "2",
        name: "Sarah Chen",
        avatar: "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
        role: "CTO",
        status: "Inactive",
        balance: 4321.87,
    },
    User {
        id: "3",
        name: "Michael Rodriguez",
        avatar: "https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80",
        role: "Designer",
        status: "Blocked",
        balance: 7654.98,
    },
    User {
        id: "4",
        name: "Emma Wilson",
        avatar: "https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80",
        role: "Developer",
        status: "Inactive",
        balance: 3456.45,
    },
    User {
        id: "5",
        name: "David Kim",
        avatar: "https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80",
        role: "Lawyer",
        status: "Active",
        balance: 9876.54,
    },
    User {
        id: "6",
        name: "Aron Thompson",
        avatar: "https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80",
        role: "Director",
        status: "Pending",
        balance: 6214.22,
    },
    User {
        id: "7",
        name: "James Brown",
        avatar: "https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80",
        role: "Product Manager",
        status: "Inactive",
        balance: 5321.77,
    },
    User {
        id: "8",
        name: "Maria Garcia",
        avatar: "https://images.unsplash.com/photo-1620075225255-8c2051b6c015?w=96&h=96&dpr=2&q=80",
        role: "Marketing Lead",
        status: "Blocked",
        balance: 8452.39,
    },
    User {
        id: "9",
        name: "Nick Johnson",
        avatar: "https://images.unsplash.com/photo-1485206412256-701ccc5b93ca?w=96&h=96&dpr=2&q=80",
        role: "Data Scientist",
        status: "Pending",
        balance: 7345.1,
    },
    User {
        id: "10",
        name: "Liam Thompson",
        avatar: "https://images.unsplash.com/photo-1542595913-85d69b0edbaf?w=96&h=96&dpr=2&q=80",
        role: "Engineer",
        status: "Inactive",
        balance: 5214.88,
    },
];

fn initials(name: &str) -> String {
    name.split(' ').filter_map(|word| word.chars().next()).collect()
}

fn money(amount: f64) -> String {
    let format = NumberFormat { minimum_fraction_digits: Some(2), ..Default::default() };
    format.format(amount, "en-US")
}

fn actions(id: &'static str) -> impl IntoView {
    let clipboard = use_clipboard(Duration::from_secs(2));
    let copy_id = move |_| {
        clipboard.copy(id);
        toast::success("Employee ID copied").description(id).show();
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Icon).with_class("size-7")>
                <Icon icon=lucide::MORE_HORIZONTAL_ICON />
            </DropdownMenuTrigger>
            <DropdownMenuContent side=Side::Bottom align=Align::Start>
                <DropdownMenuItem>"Edit"</DropdownMenuItem>
                <DropdownMenuItem on:click=copy_id>"Copy ID"</DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuItem variant=MenuItemVariant::Destructive>"Delete"</DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

#[component]
pub fn CDataGrid24() -> impl IntoView {
    let columns = vec![
        DataColumn::new("id", |user: &User| user.id)
            .header_view(|_| view! { <DataGridTableRowSelectAll /> })
            .cell(|row| view! { <DataGridTableRowSelect row=row /> })
            .size(35.0)
            .sortable(false)
            .resizable(false),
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
        DataColumn::new("role", |user: &User| user.role)
            .header_view(|column| view! { <DataGridColumnHeader title="Role" visibility=true column=column /> })
            .cell(|row| {
                let user = *row.original();
                view! { <div class="text-foreground font-medium">{user.role}</div> }
            })
            .size(150.0),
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
            .size(110.0),
        DataColumn::new("balance", |user: &User| user.balance)
            .header_view(|column| view! { <DataGridColumnHeader title="Balance" visibility=true column=column /> })
            .cell(|row| {
                let user = *row.original();
                view! { <div class="text-foreground font-medium tabular-nums">"$"{money(user.balance)}</div> }
            })
            .size(130.0),
        DataColumn::display("actions")
            .cell(|row: DataRow<User>| actions(row.original().id))
            .size(60.0)
            .sortable(false)
            .hideable(false)
            .resizable(false),
    ];
    let table = DataTable::builder(columns, USERS.to_vec())
        .row_id(|user| user.id.to_string())
        .plain_selection()
        .page_size(5)
        .sorted_by(ColumnSort::asc("name"))
        .build();
    let total: f64 = USERS.iter().map(|user| user.balance).sum();
    // The label covers every column up to the balance.
    let label_span = Signal::derive(move || table.visible_columns().len().saturating_sub(2));
    let footer = move || {
        view! {
            <DataGridTableFootRow>
                <DataGridTableFootRowCell col_span=label_span>
                    <span class="text-muted-foreground">"Total balance"</span>
                </DataGridTableFootRowCell>
                <DataGridTableFootRowCell class="font-bold tabular-nums">"$"{money(total)}</DataGridTableFootRowCell>
                <DataGridTableFootRowCell />
            </DataGridTableFootRow>
        }
    };
    view! {
        <DataGrid
            table=table
            record_count=USERS.len()
            layout=DataGridLayout { columns_pinnable: true, columns_resizable: true, columns_visibility: true, ..Default::default() }
        >
            <Card class="w-full gap-0 py-0">
                <CardHeader class="flex items-center justify-between px-3.5 py-2">
                    <div class="flex items-center gap-2">
                        <Icon icon=lucide::TABLE_ICON class="text-muted-foreground size-4" />
                        <span class="text-foreground text-sm font-medium">"Employee Balances"</span>
                    </div>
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
