use leptos::prelude::*;
use rustui::*;

#[derive(Clone, Copy, PartialEq)]
struct User {
    id: &'static str,
    name: &'static str,
    email: &'static str,
    avatar: &'static str,
    flag: &'static str,
    location: &'static str,
    balance: f64,
}

const USERS: [User; 10] = [
    User {
        id: "1",
        name: "Alex Johnson",
        email: "alex@example.com",
        avatar: "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80",
        flag: "us",
        location: "United States",
        balance: 5143.03,
    },
    User {
        id: "2",
        name: "Sarah Chen",
        email: "sarah@example.com",
        avatar: "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
        flag: "gb",
        location: "United Kingdom",
        balance: 5243.03,
    },
    User {
        id: "3",
        name: "Michael Rodriguez",
        email: "michael@example.com",
        avatar: "https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80",
        flag: "ca",
        location: "Canada",
        balance: 5343.03,
    },
    User {
        id: "4",
        name: "Emma Wilson",
        email: "emma@example.com",
        avatar: "https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80",
        flag: "au",
        location: "Australia",
        balance: 5443.03,
    },
    User {
        id: "5",
        name: "David Kim",
        email: "david@example.com",
        avatar: "https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80",
        flag: "de",
        location: "Germany",
        balance: 5543.03,
    },
    User {
        id: "6",
        name: "Aron Thompson",
        email: "lisa@example.com",
        avatar: "https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80",
        flag: "my",
        location: "Malaysia",
        balance: 5643.03,
    },
    User {
        id: "7",
        name: "James Brown",
        email: "james@example.com",
        avatar: "https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80",
        flag: "es",
        location: "Spain",
        balance: 5743.03,
    },
    User {
        id: "8",
        name: "Maria Garcia",
        email: "maria@example.com",
        avatar: "https://images.unsplash.com/photo-1620075225255-8c2051b6c015?w=96&h=96&dpr=2&q=80",
        flag: "jp",
        location: "Japan",
        balance: 5843.03,
    },
    User {
        id: "9",
        name: "Nick Johnson",
        email: "nick@example.com",
        avatar: "https://images.unsplash.com/photo-1485206412256-701ccc5b93ca?w=96&h=96&dpr=2&q=80",
        flag: "fr",
        location: "France",
        balance: 5943.03,
    },
    User {
        id: "10",
        name: "Liam Thompson",
        email: "liam@example.com",
        avatar: "https://images.unsplash.com/photo-1542595913-85d69b0edbaf?w=96&h=96&dpr=2&q=80",
        flag: "it",
        location: "Italy",
        balance: 6043.03,
    },
];

fn initials(name: &str) -> String {
    name.split(' ').filter_map(|word| word.chars().next()).collect()
}

#[component]
pub fn CDataGrid3() -> impl IntoView {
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
            .size(200.0)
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
            .size(175.0),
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
        DataColumn::new("balance", |user: &User| user.balance)
            .header("Balance ($)")
            .cell(|row| {
                let user = *row.original();
                view! { <span class="font-semibold">"$"{format!("{:.2}", user.balance)}</span> }
            })
            .size(125.0)
            .header_class("text-right rtl:text-left")
            .cell_class("text-right rtl:text-left"),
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
            layout=DataGridLayout { dense: true, ..Default::default() }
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
