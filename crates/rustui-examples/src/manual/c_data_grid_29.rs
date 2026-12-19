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

const USERS: [User; 15] = [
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
        status: "Active",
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
        status: "Active",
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
    User {
        id: "11",
        name: "Olivia Martinez",
        avatar: "https://images.unsplash.com/photo-1534528741775-53994a69daeb?w=96&h=96&dpr=2&q=80",
        role: "VP of Sales",
        status: "Active",
        balance: 11234.56,
    },
    User {
        id: "12",
        name: "Ethan Park",
        avatar: "https://images.unsplash.com/photo-1506794778202-cad84cf45f1d?w=96&h=96&dpr=2&q=80",
        role: "DevOps Lead",
        status: "Active",
        balance: 8910.33,
    },
    User {
        id: "13",
        name: "Sophie Taylor",
        avatar: "https://images.unsplash.com/photo-1544005313-94ddf0286df2?w=96&h=96&dpr=2&q=80",
        role: "UX Researcher",
        status: "Pending",
        balance: 6543.21,
    },
    User {
        id: "14",
        name: "Ryan Mitchell",
        avatar: "https://images.unsplash.com/photo-1500648767791-00dcc994a43e?w=96&h=96&dpr=2&q=80",
        role: "Architect",
        status: "Inactive",
        balance: 7821.44,
    },
    User {
        id: "15",
        name: "Isabella Wong",
        avatar: "https://images.unsplash.com/photo-1438761681033-6461ffad8d80?w=96&h=96&dpr=2&q=80",
        role: "QA Manager",
        status: "Active",
        balance: 5678.9,
    },
];

fn initials(name: &str) -> String {
    name.split(' ').filter_map(|word| word.chars().next()).collect()
}

fn money(amount: f64) -> String {
    let format = NumberFormat { minimum_fraction_digits: Some(2), ..Default::default() };
    format.format(amount, "en-US")
}

fn actions(row: DataRow<User>) -> impl IntoView {
    let clipboard = use_clipboard(Duration::from_secs(2));
    let id = row.original().id;
    let row = StoredValue::new(row);
    let is_pinned = move || row.with_value(|row| row.pinned().is_some());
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
                <DropdownMenuItem on:click=move |_| {
                    row.with_value(|row| row.pin(if row.pinned().is_some() { None } else { Some(RowEdge::Top) }));
                }>{move || if is_pinned() { "Unpin row" } else { "Pin to top" }}</DropdownMenuItem>
                <DropdownMenuItem>"Edit"</DropdownMenuItem>
                <DropdownMenuItem on:click=copy_id>"Copy ID"</DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuItem variant=MenuItemVariant::Destructive>"Delete"</DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

#[component]
pub fn CDataGrid29() -> impl IntoView {
    let columns = vec![
        DataColumn::display("pin")
            .cell(|row| view! { <DataGridTableRowPin row=row /> })
            .size(40.0)
            .sortable(false)
            .hideable(false)
            .resizable(false),
        DataColumn::new("name", |user: &User| user.name)
            .header_view(|column| view! { <DataGridColumnHeader title="User" column=column /> })
            .cell(|row| {
                let user = *row.original();
                view! {
                    <div class="flex items-center gap-3">
                        <Avatar class="size-8">
                            <AvatarImage src=user.avatar alt=user.name />
                            <AvatarFallback>{initials(user.name)}</AvatarFallback>
                        </Avatar>
                        <div class="text-foreground min-w-0 truncate font-medium">{user.name}</div>
                    </div>
                }
            })
            .min_size(150.0)
            .hideable(false)
            .auto_size(),
        DataColumn::new("role", |user: &User| user.role)
            .header_view(|column| view! { <DataGridColumnHeader title="Role" column=column /> })
            .cell(|row| {
                let user = *row.original();
                view! { <span class="text-foreground">{user.role}</span> }
            })
            .size(160.0),
        DataColumn::new("status", |user: &User| user.status)
            .header_view(|column| view! { <DataGridColumnHeader title="Status" column=column /> })
            .cell(|row| {
                let (variant, label) = match row.original().status {
                    "Active" => (BadgeVariant::SuccessOutline, "Active"),
                    "Blocked" => (BadgeVariant::DestructiveOutline, "Blocked"),
                    "Inactive" => (BadgeVariant::InfoOutline, "Inactive"),
                    _ => (BadgeVariant::WarningOutline, "Pending"),
                };
                view! { <Badge variant=variant>{label}</Badge> }
            })
            .size(120.0),
        DataColumn::new("balance", |user: &User| user.balance)
            .header_view(|column| view! { <DataGridColumnHeader title="Balance" column=column /> })
            .cell(|row| {
                let user = *row.original();
                view! { <span class="text-foreground tabular-nums">"$"{money(user.balance)}</span> }
            })
            .size(140.0),
        DataColumn::display("actions").cell(actions).size(60.0).sortable(false).hideable(false).resizable(false),
    ];
    let table = DataTable::builder(columns, USERS.to_vec())
        .row_id(|user| user.id.to_string())
        .page_size(10)
        .sorted_by(ColumnSort::asc("name"))
        .keep_pinned_rows(true)
        .build();
    let pinned_count = move || table.row_pinning().with(|pinning| pinning.top.len());
    view! {
        <DataGrid
            table=table
            record_count=USERS.len()
            layout=DataGridLayout { rows_pinnable: true, columns_resizable: true, ..Default::default() }
        >
            <Card class="w-full gap-0 p-0">
                <CardHeader class="flex items-center justify-between px-3 py-2">
                    <div class="flex items-center gap-2">
                        <span class="text-foreground text-sm font-medium">"Team Members"</span>
                        {move || (pinned_count() > 0).then(|| view! {
                            <Badge variant=BadgeVariant::PrimaryOutline size=BadgeSize::Sm>
                                {pinned_count} " pinned"
                            </Badge>
                        })}
                    </div>
                    <div class="flex items-center gap-1">
                        {move || (pinned_count() > 0).then(|| view! {
                            <Button
                                variant=ButtonVariant::Ghost
                                size=ButtonSize::Sm
                                on:click=move |_| table.row_pinning().set(RowPinning::default())
                            >
                                "Unpin all"
                            </Button>
                        })}
                        <Button variant=ButtonVariant::Ghost size=ButtonSize::Icon class="size-8">
                            <Icon icon=lucide::REFRESH_CW_ICON class="size-4" />
                        </Button>
                    </div>
                </CardHeader>
                <CardContent class="p-0">
                    <Card class="p-0">
                        <DataGridContainer>
                            <DataGridScrollArea>
                                <DataGridTable />
                            </DataGridScrollArea>
                        </DataGridContainer>
                    </Card>
                </CardContent>
                <CardFooter class="border-none bg-transparent! px-3 py-2">
                    <DataGridPagination />
                </CardFooter>
            </Card>
        </DataGrid>
    }
}
