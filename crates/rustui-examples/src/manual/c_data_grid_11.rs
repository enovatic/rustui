use leptos::prelude::*;
use rustui::*;

#[derive(Clone, Copy, PartialEq)]
struct User {
    id: &'static str,
    name: &'static str,
    avatar: &'static str,
    email: &'static str,
    company: &'static str,
    role: &'static str,
    balance: f64,
}

const USERS: [User; 12] = [
    User {
        id: "1",
        name: "Alex Johnson",
        avatar: "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80",
        email: "alex@apple.com",
        company: "Apple",
        role: "CEO",
        balance: 5143.03,
    },
    User {
        id: "2",
        name: "Sarah Chen",
        avatar: "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
        email: "sarah@openai.com",
        company: "OpenAI",
        role: "CTO",
        balance: 4321.87,
    },
    User {
        id: "3",
        name: "Michael Rodriguez",
        avatar: "https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80",
        email: "michael@meta.com",
        company: "Meta",
        role: "Designer",
        balance: 7654.98,
    },
    User {
        id: "4",
        name: "Emma Wilson",
        avatar: "https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80",
        email: "emma@tesla.com",
        company: "Tesla",
        role: "Developer",
        balance: 3456.45,
    },
    User {
        id: "5",
        name: "David Kim",
        avatar: "https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80",
        email: "david@sap.com",
        company: "SAP",
        role: "Lawyer",
        balance: 9876.54,
    },
    User {
        id: "6",
        name: "Aron Thompson",
        avatar: "https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80",
        email: "aron@keenthemes.com",
        company: "Keenthemes",
        role: "Director",
        balance: 6214.22,
    },
    User {
        id: "7",
        name: "James Brown",
        avatar: "https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80",
        email: "james@bbva.es",
        company: "BBVA",
        role: "Product Manager",
        balance: 5321.77,
    },
    User {
        id: "8",
        name: "Maria Garcia",
        avatar: "https://images.unsplash.com/photo-1620075225255-8c2051b6c015?w=96&h=96&dpr=2&q=80",
        email: "maria@sony.jp",
        company: "Sony",
        role: "Marketing Lead",
        balance: 8452.39,
    },
    User {
        id: "9",
        name: "Nick Johnson",
        avatar: "https://images.unsplash.com/photo-1485206412256-701ccc5b93ca?w=96&h=96&dpr=2&q=80",
        email: "nick@lvmh.fr",
        company: "LVMH",
        role: "Data Scientist",
        balance: 7345.1,
    },
    User {
        id: "10",
        name: "Liam Thompson",
        avatar: "https://images.unsplash.com/photo-1542595913-85d69b0edbaf?w=96&h=96&dpr=2&q=80",
        email: "liam@eni.it",
        company: "ENI",
        role: "Engineer",
        balance: 5214.88,
    },
    User {
        id: "11",
        name: "Alex Johnson",
        avatar: "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80",
        email: "alex@vale.br",
        company: "Vale",
        role: "Software Engineer",
        balance: 9421.5,
    },
    User {
        id: "12",
        name: "Sarah Chen",
        avatar: "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
        email: "sarah@tata.in",
        company: "Tata",
        role: "Sales Manager",
        balance: 4521.67,
    },
];

fn initials(name: &str) -> String {
    name.split(' ').filter_map(|word| word.chars().next()).collect()
}

#[component]
pub fn CDataGrid11() -> impl IntoView {
    let columns = vec![
        DataColumn::new("name", |user: &User| user.name)
            .header_view(|column| view! { <DataGridColumnHeader title="Staff" column=column /> })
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
            .hideable(false),
        DataColumn::new("company", |user: &User| user.company)
            .header_view(|column| view! { <DataGridColumnHeader title="Company" column=column /> })
            .cell(|row| {
                let user = *row.original();
                view! { <span>{user.company}</span> }
            })
            .size(100.0)
            .hideable(false),
        DataColumn::new("role", |user: &User| user.role)
            .header_view(|column| view! { <DataGridColumnHeader title="Occupation" column=column /> })
            .cell(|row| {
                let user = *row.original();
                view! { <span>{user.role}</span> }
            })
            .size(150.0)
            .hideable(false),
        DataColumn::new("balance", |user: &User| user.balance)
            .header_view(|column| view! { <DataGridColumnHeader title="Dividend" column=column /> })
            .cell(|row| {
                let user = *row.original();
                view! { <span>"$"{format!("{:.2}", user.balance)}</span> }
            })
            .size(120.0)
            .hideable(false)
            .cell_class("font-semibold"),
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
