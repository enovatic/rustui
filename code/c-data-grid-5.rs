use leptos::prelude::*;
use rustui::*;

#[derive(Clone, Copy, PartialEq)]
struct User {
    id: &'static str,
    name: &'static str,
    avatar: &'static str,
    flag: &'static str,
    email: &'static str,
    location: &'static str,
    balance: f64,
}

const USERS: [User; 12] = [
    User {
        id: "1",
        name: "Alex Johnson",
        avatar: "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80",
        flag: "us",
        email: "alex@apple.com",
        location: "United States",
        balance: 5143.03,
    },
    User {
        id: "2",
        name: "Sarah Chen",
        avatar: "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
        flag: "gb",
        email: "sarah@openai.com",
        location: "United Kingdom",
        balance: 4321.87,
    },
    User {
        id: "3",
        name: "Michael Rodriguez",
        avatar: "https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80",
        flag: "ca",
        email: "michael@meta.com",
        location: "Canada",
        balance: 7654.98,
    },
    User {
        id: "4",
        name: "Emma Wilson",
        avatar: "https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80",
        flag: "au",
        email: "emma@tesla.com",
        location: "Australia",
        balance: 3456.45,
    },
    User {
        id: "5",
        name: "David Kim",
        avatar: "https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80",
        flag: "de",
        email: "david@sap.com",
        location: "Germany",
        balance: 9876.54,
    },
    User {
        id: "6",
        name: "Aron Thompson",
        avatar: "https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80",
        flag: "my",
        email: "aron@keenthemes.com",
        location: "Malaysia",
        balance: 6214.22,
    },
    User {
        id: "7",
        name: "James Brown",
        avatar: "https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80",
        flag: "es",
        email: "james@bbva.es",
        location: "Spain",
        balance: 5321.77,
    },
    User {
        id: "8",
        name: "Maria Garcia",
        avatar: "https://images.unsplash.com/photo-1620075225255-8c2051b6c015?w=96&h=96&dpr=2&q=80",
        flag: "jp",
        email: "maria@sony.jp",
        location: "Japan",
        balance: 8452.39,
    },
    User {
        id: "9",
        name: "Nick Johnson",
        avatar: "https://images.unsplash.com/photo-1485206412256-701ccc5b93ca?w=96&h=96&dpr=2&q=80",
        flag: "fr",
        email: "nick@lvmh.fr",
        location: "France",
        balance: 7345.1,
    },
    User {
        id: "10",
        name: "Liam Thompson",
        avatar: "https://images.unsplash.com/photo-1542595913-85d69b0edbaf?w=96&h=96&dpr=2&q=80",
        flag: "it",
        email: "liam@eni.it",
        location: "Italy",
        balance: 5214.88,
    },
    User {
        id: "11",
        name: "Alex Johnson",
        avatar: "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80",
        flag: "br",
        email: "alex@vale.br",
        location: "Brazil",
        balance: 9421.5,
    },
    User {
        id: "12",
        name: "Sarah Chen",
        avatar: "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
        flag: "in",
        email: "sarah@tata.in",
        location: "India",
        balance: 4521.67,
    },
];

fn initials(name: &str) -> String {
    name.split(' ').filter_map(|word| word.chars().next()).collect()
}

#[component]
pub fn CDataGrid5() -> impl IntoView {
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
            .size(175.0)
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
            .size(180.0),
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
            .size(170.0),
        DataColumn::new("balance", |user: &User| user.balance)
            .header("Balance ($)")
            .cell(|row| {
                let user = *row.original();
                view! { <span class="font-semibold">"$"{format!("{:.2}", user.balance)}</span> }
            })
            .size(120.0)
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
            layout=DataGridLayout { striped: true, row_rounded: true, ..Default::default() }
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
