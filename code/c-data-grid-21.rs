use leptos::prelude::*;
use rustui::*;

#[derive(Clone, Copy, PartialEq)]
struct User {
    id: &'static str,
    name: &'static str,
    avatar: &'static str,
    status: &'static str,
    email: &'static str,
}

const USERS: [User; 12] = [
    User {
        id: "1",
        name: "Alex Johnson",
        avatar: "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80",
        status: "active",
        email: "alex@example.com",
    },
    User {
        id: "2",
        name: "Sarah Chen",
        avatar: "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
        status: "inactive",
        email: "sarah@example.com",
    },
    User {
        id: "3",
        name: "Michael Rodriguez",
        avatar: "https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80",
        status: "active",
        email: "michael@example.com",
    },
    User {
        id: "4",
        name: "Emma Wilson",
        avatar: "https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80",
        status: "inactive",
        email: "emma@example.com",
    },
    User {
        id: "5",
        name: "David Kim",
        avatar: "https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80",
        status: "active",
        email: "david@example.com",
    },
    User {
        id: "6",
        name: "Aron Thompson",
        avatar: "https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80",
        status: "active",
        email: "lisa@example.com",
    },
    User {
        id: "7",
        name: "James Brown",
        avatar: "https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80",
        status: "inactive",
        email: "james@example.com",
    },
    User {
        id: "8",
        name: "Maria Garcia",
        avatar: "https://images.unsplash.com/photo-1620075225255-8c2051b6c015?w=96&h=96&dpr=2&q=80",
        status: "active",
        email: "maria@example.com",
    },
    User {
        id: "9",
        name: "Nick Johnson",
        avatar: "https://images.unsplash.com/photo-1485206412256-701ccc5b93ca?w=96&h=96&dpr=2&q=80",
        status: "inactive",
        email: "nick@example.com",
    },
    User {
        id: "10",
        name: "Liam Thompson",
        avatar: "https://images.unsplash.com/photo-1542595913-85d69b0edbaf?w=96&h=96&dpr=2&q=80",
        status: "inactive",
        email: "liam@example.com",
    },
    User {
        id: "11",
        name: "Alex Johnson",
        avatar: "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80",
        status: "inactive",
        email: "alex@example.com",
    },
    User {
        id: "12",
        name: "Sarah Chen",
        avatar: "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
        status: "active",
        email: "sarah@example.com",
    },
];

fn initials(name: &str) -> String {
    name.split(' ').filter_map(|word| word.chars().next()).collect()
}

#[component]
pub fn CDataGrid21() -> impl IntoView {
    let is_loading = RwSignal::new(true);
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
                        <div class="space-y-px">
                            <div class="text-foreground font-medium">{user.name}</div>
                            <div class="text-muted-foreground">{user.email}</div>
                        </div>
                    </div>
                }
            })
            .size(200.0)
            .hideable(false)
            .skeleton(|| {
                view! {
                    <div class="flex h-[41px] items-center gap-3">
                        <Skeleton class="size-8 rounded-full" />
                        <div class="space-y-1">
                            <Skeleton class="h-5 w-24" />
                            <Skeleton class="h-4 w-16" />
                        </div>
                    </div>
                }
            }),
        DataColumn::new("email", |user: &User| user.email)
            .header_view(|column| view! { <DataGridColumnHeader title="Email" visibility=true column=column /> })
            .cell(|row| {
                let user = *row.original();
                view! {
                    <div class="truncate">
                        <a href=format!("mailto:{}", user.email) class="hover:text-primary hover:underline">
                            {user.email}
                        </a>
                    </div>
                }
            })
            .size(150.0)
            .cell_class("text-left")
            .skeleton(|| view! { <Skeleton class="h-7 w-28" /> }),
        DataColumn::new("status", |user: &User| user.status)
            .header_view(|column| view! { <DataGridColumnHeader title="Status" visibility=true column=column /> })
            .cell(|row| {
                let (variant, label) = match row.original().status {
                    "active" => (BadgeVariant::SuccessOutline, "Approved"),
                    _ => (BadgeVariant::WarningOutline, "Pending"),
                };
                view! { <Badge variant=variant>{label}</Badge> }
            })
            .size(100.0)
            .resizable(false)
            .skeleton(|| view! { <Skeleton class="h-7 w-16" /> }),
    ];
    let table = DataTable::builder(columns, USERS.to_vec())
        .row_id(|user| user.id.to_string())
        .page_size(5)
        .sorted_by(ColumnSort::desc("name"))
        .build();
    view! {
        <DataGrid
            table=table
            record_count=USERS.len()
            is_loading=is_loading
            classes=DataGridClasses { edge_cell: "px-5".to_string(), ..Default::default() }
            layout=DataGridLayout { columns_pinnable: true, columns_movable: true, columns_visibility: true, ..Default::default() }
        >
            <Card class="w-full gap-3 py-3.5">
                <CardHeader class="flex items-center justify-between px-3.5">
                    <CardTitle>"Employees"</CardTitle>
                    <CardAction>
                        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on:click=move |_| is_loading.update(|loading| *loading = !*loading)>
                            {move || if is_loading.get() { "Disable Loading" } else { "Enable Loading" }}
                        </Button>
                    </CardAction>
                </CardHeader>
                <div class="w-full px-3.5">
                    <Card class="p-0">
                        <DataGridContainer>
                            <DataGridScrollArea>
                                <DataGridTable />
                            </DataGridScrollArea>
                        </DataGridContainer>
                    </Card>
                </div>
                <CardFooter class="border-none bg-transparent! px-3.5 py-0">
                    <DataGridPagination />
                </CardFooter>
            </Card>
        </DataGrid>
    }
}
