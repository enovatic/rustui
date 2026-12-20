use leptos::prelude::*;
use rustui::*;

#[derive(Clone, Copy, PartialEq)]
struct User {
    id: &'static str,
    name: &'static str,
    avatar: &'static str,
    flag: &'static str,
    email: &'static str,
    joined: &'static str,
    location: &'static str,
}

const USERS: [User; 12] = [
    User {
        id: "1",
        name: "Alex Johnson",
        avatar: "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80",
        flag: "us",
        email: "alex@apple.com",
        joined: "Jan, 2026",
        location: "United States",
    },
    User {
        id: "2",
        name: "Sarah Chen",
        avatar: "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
        flag: "gb",
        email: "sarah@openai.com",
        joined: "Jul, 2025",
        location: "United Kingdom",
    },
    User {
        id: "3",
        name: "Michael Rodriguez",
        avatar: "https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80",
        flag: "ca",
        email: "michael@meta.com",
        joined: "Mar, 2019",
        location: "Canada",
    },
    User {
        id: "4",
        name: "Emma Wilson",
        avatar: "https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80",
        flag: "au",
        email: "emma@tesla.com",
        joined: "Jan, 2024",
        location: "Australia",
    },
    User {
        id: "5",
        name: "David Kim",
        avatar: "https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80",
        flag: "de",
        email: "david@sap.com",
        joined: "May, 2023",
        location: "Germany",
    },
    User {
        id: "6",
        name: "Aron Thompson",
        avatar: "https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80",
        flag: "my",
        email: "aron@keenthemes.com",
        joined: "Nov, 2018",
        location: "Malaysia",
    },
    User {
        id: "7",
        name: "James Brown",
        avatar: "https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80",
        flag: "es",
        email: "james@bbva.es",
        joined: "Jun, 2021",
        location: "Spain",
    },
    User {
        id: "8",
        name: "Maria Garcia",
        avatar: "https://images.unsplash.com/photo-1620075225255-8c2051b6c015?w=96&h=96&dpr=2&q=80",
        flag: "jp",
        email: "maria@sony.jp",
        joined: "Oct, 2020",
        location: "Japan",
    },
    User {
        id: "9",
        name: "Nick Johnson",
        avatar: "https://images.unsplash.com/photo-1485206412256-701ccc5b93ca?w=96&h=96&dpr=2&q=80",
        flag: "fr",
        email: "nick@lvmh.fr",
        joined: "Sep, 2019",
        location: "France",
    },
    User {
        id: "10",
        name: "Liam Thompson",
        avatar: "https://images.unsplash.com/photo-1542595913-85d69b0edbaf?w=96&h=96&dpr=2&q=80",
        flag: "it",
        email: "liam@eni.it",
        joined: "Feb, 2023",
        location: "Italy",
    },
    User {
        id: "11",
        name: "Alex Johnson",
        avatar: "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80",
        flag: "br",
        email: "alex@vale.br",
        joined: "Dec, 2022",
        location: "Brazil",
    },
    User {
        id: "12",
        name: "Sarah Chen",
        avatar: "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
        flag: "in",
        email: "sarah@tata.in",
        joined: "Mar, 2020",
        location: "India",
    },
];

fn initials(name: &str) -> String {
    name.split(' ').filter_map(|word| word.chars().next()).collect()
}

#[component]
pub fn CDataGrid6() -> impl IntoView {
    let columns = vec![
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
            .size(225.0)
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
            .size(200.0),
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
            .size(175.0),
        DataColumn::new("joined", |user: &User| user.joined)
            .header("Joined")
            .size(120.0)
            .cell_class("font-medium"),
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
            layout=DataGridLayout { width: DataGridWidth::Auto, ..Default::default() }
        >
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
