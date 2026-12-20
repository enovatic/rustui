use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[derive(Clone, Copy, PartialEq)]
struct User {
    id: &'static str,
    name: &'static str,
    avatar: &'static str,
    status: &'static str,
    flag: &'static str,
    email: &'static str,
    location: &'static str,
}

const USERS: [User; 12] = [
    User {
        id: "1",
        name: "Alex Johnson",
        avatar: "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80",
        status: "active",
        flag: "us",
        email: "alex@apple.com",
        location: "United States",
    },
    User {
        id: "2",
        name: "Sarah Chen",
        avatar: "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
        status: "inactive",
        flag: "gb",
        email: "sarah@openai.com",
        location: "United Kingdom",
    },
    User {
        id: "3",
        name: "Michael Rodriguez",
        avatar: "https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80",
        status: "active",
        flag: "ca",
        email: "michael@meta.com",
        location: "Canada",
    },
    User {
        id: "4",
        name: "Emma Wilson",
        avatar: "https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80",
        status: "inactive",
        flag: "au",
        email: "emma@tesla.com",
        location: "Australia",
    },
    User {
        id: "5",
        name: "David Kim",
        avatar: "https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80",
        status: "active",
        flag: "de",
        email: "david@sap.com",
        location: "Germany",
    },
    User {
        id: "6",
        name: "Aron Thompson",
        avatar: "https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80",
        status: "active",
        flag: "my",
        email: "aron@keenthemes.com",
        location: "Malaysia",
    },
    User {
        id: "7",
        name: "James Brown",
        avatar: "https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80",
        status: "inactive",
        flag: "es",
        email: "james@bbva.es",
        location: "Spain",
    },
    User {
        id: "8",
        name: "Maria Garcia",
        avatar: "https://images.unsplash.com/photo-1620075225255-8c2051b6c015?w=96&h=96&dpr=2&q=80",
        status: "active",
        flag: "jp",
        email: "maria@sony.jp",
        location: "Japan",
    },
    User {
        id: "9",
        name: "Nick Johnson",
        avatar: "https://images.unsplash.com/photo-1485206412256-701ccc5b93ca?w=96&h=96&dpr=2&q=80",
        status: "active",
        flag: "fr",
        email: "nick@lvmh.fr",
        location: "France",
    },
    User {
        id: "10",
        name: "Liam Thompson",
        avatar: "https://images.unsplash.com/photo-1542595913-85d69b0edbaf?w=96&h=96&dpr=2&q=80",
        status: "inactive",
        flag: "it",
        email: "liam@eni.it",
        location: "Italy",
    },
    User {
        id: "11",
        name: "Alex Johnson",
        avatar: "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80",
        status: "active",
        flag: "br",
        email: "alex@vale.br",
        location: "Brazil",
    },
    User {
        id: "12",
        name: "Sarah Chen",
        avatar: "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
        status: "active",
        flag: "in",
        email: "sarah@tata.in",
        location: "India",
    },
];

fn initials(name: &str) -> String {
    name.split(' ').filter_map(|word| word.chars().next()).collect()
}

#[component]
pub fn CDataGrid20() -> impl IntoView {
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
            .min_size(200.0)
            .hideable(false)
            .auto_size(),
        DataColumn::new("location", |user: &User| user.location)
            .header_view(|column| view! { <DataGridColumnHeader title="Location" visibility=true column=column /> })
            .cell(|row| {
                let user = *row.original();
                view! {
                    <div class="flex items-center gap-1.5">
                        <img src=format!("https://flagcdn.com/{}.svg", user.flag.to_lowercase()) alt=user.flag class="size-4 rounded-full object-cover" />
                        <div class="text-foreground font-medium">{user.location}</div>
                    </div>
                }
            })
            .size(200.0),
        DataColumn::new("status", |user: &User| user.status)
            .header_view(|column| view! { <DataGridColumnHeader title="Status" visibility=true column=column /> })
            .cell(|row| {
                let (variant, label) = match row.original().status {
                    "active" => (BadgeVariant::PrimaryOutline, "Approved"),
                    _ => (BadgeVariant::DestructiveOutline, "Pending"),
                };
                view! { <Badge variant=variant>{label}</Badge> }
            })
            .size(200.0)
            .resizable(false),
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
            layout=DataGridLayout { columns_pinnable: true, columns_resizable: true, columns_movable: true, columns_visibility: true, ..Default::default() }
        >
            <Card class="w-full gap-3 py-3.5">
                <CardHeader class="flex items-center justify-between px-3.5">
                    <CardTitle>"Users"</CardTitle>
                    <CardAction>
                        <DataGridColumnVisibility trigger=button_as(ButtonVariant::Outline, ButtonSize::Sm)>
                            <Icon icon=lucide::SETTINGS2_ICON decorative=false attr:aria-hidden="true" />
                            "Columns"
                        </DataGridColumnVisibility>
                    </CardAction>
                </CardHeader>
                <div class="w-full border-y">
                    <DataGridScrollArea>
                        <DataGridTable />
                    </DataGridScrollArea>
                </div>
                <CardFooter class="border-none bg-transparent! px-3.5 py-0">
                    <DataGridPagination />
                </CardFooter>
            </Card>
        </DataGrid>
    }
}
