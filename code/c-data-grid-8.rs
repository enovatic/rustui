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
    details: &'static str,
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
        details: "Alex is a visionary leader at Apple, focusing on innovation and team growth.",
    },
    User {
        id: "2",
        name: "Sarah Chen",
        avatar: "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
        status: "inactive",
        flag: "gb",
        email: "sarah@openai.com",
        location: "United Kingdom",
        details: "Sarah is a technology pioneer specializing in artificial intelligence and machine learning.",
    },
    User {
        id: "3",
        name: "Michael Rodriguez",
        avatar: "https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80",
        status: "active",
        flag: "ca",
        email: "michael@meta.com",
        location: "Canada",
        details: "Michael is a creative designer passionate about building user-centric experiences.",
    },
    User {
        id: "4",
        name: "Emma Wilson",
        avatar: "https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80",
        status: "inactive",
        flag: "au",
        email: "emma@tesla.com",
        location: "Australia",
        details: "Emma is a talented developer focused on innovative solutions in automotive technology.",
    },
    User {
        id: "5",
        name: "David Kim",
        avatar: "https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80",
        status: "active",
        flag: "de",
        email: "david@sap.com",
        location: "Germany",
        details: "David is a corporate lawyer specializing in technology and software agreements.",
    },
    User {
        id: "6",
        name: "Aron Thompson",
        avatar: "https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80",
        status: "active",
        flag: "my",
        email: "aron@keenthemes.com",
        location: "Malaysia",
        details: "Aron oversees product development and team leadership at Keenthemes.",
    },
    User {
        id: "7",
        name: "James Brown",
        avatar: "https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80",
        status: "inactive",
        flag: "es",
        email: "james@bbva.es",
        location: "Spain",
        details: "James manages product development and strategy for BBVA's digital platforms.",
    },
    User {
        id: "8",
        name: "Maria Garcia",
        avatar: "https://images.unsplash.com/photo-1620075225255-8c2051b6c015?w=96&h=96&dpr=2&q=80",
        status: "active",
        flag: "jp",
        email: "maria@sony.jp",
        location: "Japan",
        details: "Maria leads innovative marketing campaigns for Sony's flagship products.",
    },
    User {
        id: "9",
        name: "Nick Johnson",
        avatar: "https://images.unsplash.com/photo-1485206412256-701ccc5b93ca?w=96&h=96&dpr=2&q=80",
        status: "inactive",
        flag: "fr",
        email: "nick@lvmh.fr",
        location: "France",
        details: "Nick is a data scientist optimizing sales and marketing analytics at LVMH.",
    },
    User {
        id: "10",
        name: "Liam Thompson",
        avatar: "https://images.unsplash.com/photo-1542595913-85d69b0edbaf?w=96&h=96&dpr=2&q=80",
        status: "inactive",
        flag: "it",
        email: "liam@eni.it",
        location: "Italy",
        details: "Liam is a lead engineer developing sustainable energy solutions at ENI.",
    },
    User {
        id: "11",
        name: "Alex Johnson",
        avatar: "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80",
        status: "inactive",
        flag: "br",
        email: "alex@vale.br",
        location: "Brazil",
        details: "Alex develops cutting-edge software to optimize mining operations at Vale.",
    },
    User {
        id: "12",
        name: "Sarah Chen",
        avatar: "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
        status: "active",
        flag: "in",
        email: "sarah@tata.in",
        location: "India",
        details: "Sarah manages international sales for Tata's industrial and automotive products.",
    },
];

fn initials(name: &str) -> String {
    name.split(' ').filter_map(|word| word.chars().next()).collect()
}

#[component]
pub fn CDataGrid8() -> impl IntoView {
    let columns = vec![
        DataColumn::display("id")
            .cell(|row| {
                row.can_expand().then(|| {
                    let toggle = row.clone();
                    let icon = move || if row.is_expanded() { lucide::CHEVRON_UP_ICON } else { lucide::CHEVRON_DOWN_ICON };
                    view! {
                        <Button
                            variant=ButtonVariant::Ghost
                            class="size-6 text-muted-foreground hover:bg-transparent"
                            on:click=move |_| toggle.toggle_expanded()
                        >
                            {move || view! { <Icon icon=icon() decorative=false attr:aria-hidden="true" /> }}
                        </Button>
                    }
                })
            })
            .size(25.0)
            .expanded_content(|row: DataRow<User>| {
                let user = *row.original();
                view! {
                    <div class="text-muted-foreground ms-12 py-3 text-sm">{user.details}</div>
                }
            }),
        DataColumn::new("name", |user: &User| user.name)
            .header("Name")
            .cell(|row| {
                let user = *row.original();
                view! {
                    <div class="flex items-center gap-2">
                        <Avatar class="size-6">
                            <AvatarImage src=user.avatar alt=user.name />
                            <AvatarFallback>{initials(user.name)}</AvatarFallback>
                        </Avatar>
                        <a href="#" class="text-foreground hover:text-primary font-medium">{user.name}</a>
                    </div>
                }
            })
            .size(150.0)
            .hideable(false),
        DataColumn::new("email", |user: &User| user.email)
            .header("Email")
            .cell(|row| {
                let user = *row.original();
                view! {
                    <a href=format!("mailto:{}", user.email) class="hover:text-primary hover:underline">
                        {user.email}
                    </a>
                }
            })
            .size(150.0),
        DataColumn::new("location", |user: &User| user.location)
            .header("Location")
            .cell(|row| {
                let user = *row.original();
                view! {
                    <div class="flex items-center gap-1.5">
                        <img src=format!("https://flagcdn.com/{}.svg", user.flag.to_lowercase()) alt=user.flag class="size-4 rounded-full object-cover" />
                        <div class="text-foreground font-medium">{user.location}</div>
                    </div>
                }
            })
            .size(175.0)
            .cell_class("text-start"),
        DataColumn::new("status", |user: &User| user.status)
            .header("Status")
            .cell(|row| {
                let (variant, label) = match row.original().status {
                    "active" => (BadgeVariant::SuccessOutline, "Approved"),
                    _ => (BadgeVariant::WarningOutline, "Pending"),
                };
                view! { <Badge variant=variant>{label}</Badge> }
            })
            .size(100.0),
    ];
    let table = DataTable::builder(columns, USERS.to_vec())
        .row_id(|user| user.id.to_string())
        .page_size(5)
        .sorted_by(ColumnSort::desc("name"))
        .can_expand(|user| !user.details.is_empty())
        .build();
    view! {
        <DataGrid table=table record_count=USERS.len()>
            <div class="w-full space-y-2.5">
                <DataGridContainer>
                    <DataGridScrollArea>
                        <DataGridTable />
                    </DataGridScrollArea>
                </DataGridContainer>
                <DataGridPagination />
            </div>
        </DataGrid>
    }
}
