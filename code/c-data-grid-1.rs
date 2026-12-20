use leptos::prelude::*;
use rustui::*;

#[derive(Clone, Copy, PartialEq)]
struct User {
    id: &'static str,
    name: &'static str,
    email: &'static str,
    flag: &'static str,
    location: &'static str,
    balance: f64,
}

const USERS: [User; 10] = [
    User {
        id: "1",
        name: "Alex Johnson",
        email: "alex@example.com",
        flag: "us",
        location: "United States",
        balance: 5143.03,
    },
    User {
        id: "2",
        name: "Sarah Chen",
        email: "sarah@example.com",
        flag: "gb",
        location: "United Kingdom",
        balance: 5243.03,
    },
    User {
        id: "3",
        name: "Michael Rodriguez",
        email: "michael@example.com",
        flag: "ca",
        location: "Canada",
        balance: 5343.03,
    },
    User {
        id: "4",
        name: "Emma Wilson",
        email: "emma@example.com",
        flag: "au",
        location: "Australia",
        balance: 5443.03,
    },
    User { id: "5", name: "David Kim", email: "david@example.com", flag: "de", location: "Germany", balance: 5543.03 },
    User {
        id: "6",
        name: "Aron Thompson",
        email: "lisa@example.com",
        flag: "my",
        location: "Malaysia",
        balance: 5643.03,
    },
    User { id: "7", name: "James Brown", email: "james@example.com", flag: "es", location: "Spain", balance: 5743.03 },
    User { id: "8", name: "Maria Garcia", email: "maria@example.com", flag: "jp", location: "Japan", balance: 5843.03 },
    User { id: "9", name: "Nick Johnson", email: "nick@example.com", flag: "fr", location: "France", balance: 5943.03 },
    User {
        id: "10",
        name: "Liam Thompson",
        email: "liam@example.com",
        flag: "it",
        location: "Italy",
        balance: 6043.03,
    },
];

#[component]
pub fn CDataGrid1() -> impl IntoView {
    let columns = vec![
        DataColumn::new("name", |user: &User| user.name)
            .header("Name")
            .size(150.0),
        DataColumn::new("email", |user: &User| user.email)
            .header("Email")
            .cell(|row| {
                let user = *row.original();
                view! {
                    <div class="truncate">
                        <a href=format!("mailto:{}", user.email) class="hover:text-primary truncate hover:underline">
                            {user.email}
                        </a>
                    </div>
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
                        <div class="text-foreground">{user.location}</div>
                    </div>
                }
            })
            .size(175.0),
        DataColumn::new("balance", |user: &User| user.balance)
            .header("Balance ($)")
            .cell(|row| view! { "$" {format!("{:.2}", row.original().balance)} })
            .size(100.0)
            .header_class("text-right rtl:text-left")
            .cell_class("text-right rtl:text-left"),
    ];
    let table = DataTable::builder(columns, USERS.to_vec())
        .row_id(|user| user.id.to_string())
        .page_size(5)
        .sorted_by(ColumnSort::desc("name"))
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
