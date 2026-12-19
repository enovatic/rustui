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
        email: "alex@apple.com",
    },
    User {
        id: "2",
        name: "Sarah Chen",
        avatar: "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
        status: "inactive",
        email: "sarah@openai.com",
    },
    User {
        id: "3",
        name: "Michael Rodriguez",
        avatar: "https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80",
        status: "active",
        email: "michael@meta.com",
    },
    User {
        id: "4",
        name: "Emma Wilson",
        avatar: "https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80",
        status: "inactive",
        email: "emma@tesla.com",
    },
    User {
        id: "5",
        name: "David Kim",
        avatar: "https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80",
        status: "inactive",
        email: "david@sap.com",
    },
    User {
        id: "6",
        name: "Aron Thompson",
        avatar: "https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80",
        status: "active",
        email: "aron@keenthemes.com",
    },
    User {
        id: "7",
        name: "James Brown",
        avatar: "https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80",
        status: "inactive",
        email: "james@bbva.es",
    },
    User {
        id: "8",
        name: "Maria Garcia",
        avatar: "https://images.unsplash.com/photo-1620075225255-8c2051b6c015?w=96&h=96&dpr=2&q=80",
        status: "inactive",
        email: "maria@sony.jp",
    },
    User {
        id: "9",
        name: "Nick Johnson",
        avatar: "https://images.unsplash.com/photo-1485206412256-701ccc5b93ca?w=96&h=96&dpr=2&q=80",
        status: "inactive",
        email: "nick@lvmh.fr",
    },
    User {
        id: "10",
        name: "Liam Thompson",
        avatar: "https://images.unsplash.com/photo-1542595913-85d69b0edbaf?w=96&h=96&dpr=2&q=80",
        status: "inactive",
        email: "liam@eni.it",
    },
    User {
        id: "11",
        name: "Alex Johnson",
        avatar: "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80",
        status: "active",
        email: "alex@vale.br",
    },
    User {
        id: "12",
        name: "Sarah Chen",
        avatar: "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
        status: "active",
        email: "sarah@tata.in",
    },
];

fn initials(name: &str) -> String {
    name.split(' ').filter_map(|part| part.chars().next()).collect()
}

/// Ordre obtenu en posant l'élément tenu à la place de celui qu'il vise.
fn reorder<T: Clone>(items: &[T], event: &DragEvent, id: impl Fn(&T) -> &str) -> Option<Vec<T>> {
    let place = |target: &str| items.iter().position(|item| id(item) == target);
    Some(array_move(items, place(&event.active)?, place(event.over.as_deref()?)?))
}

#[component]
pub fn CDataGrid13() -> impl IntoView {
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
                        <a href="#" class="text-foreground hover:text-primary font-medium">
                            {user.name}
                        </a>
                    </div>
                }
            })
            .size(175.0)
            .hideable(false),
        DataColumn::new("email", |user: &User| user.email)
            .header("Email")
            .cell(|row| {
                let email = row.original().email;
                view! {
                    <a href=format!("mailto:{email}") class="hover:text-primary hover:underline">
                        {email}
                    </a>
                }
            })
            .size(140.0),
        DataColumn::new("status", |user: &User| user.status)
            .header("Status")
            .cell(|row| {
                let (variant, label) = match row.original().status {
                    "active" => (BadgeVariant::SuccessLight, "Approved"),
                    _ => (BadgeVariant::WarningLight, "Pending"),
                };
                view! { <Badge variant=variant>{label}</Badge> }
            })
            .size(100.0),
    ];
    let table = DataTable::builder(columns, USERS.to_vec())
        .row_id(|user| user.id.to_string())
        .page_size(5)
        .sorted_by(ColumnSort::desc("name"))
        .column_order(["name", "email", "status"])
        .build();
    let move_column = move |event: DragEvent| {
        table.column_order().update(|order| {
            if let Some(moved) = reorder(order, &event, |id| id) {
                *order = moved;
            }
        });
    };
    view! {
        <DataGrid
            table=table
            record_count=USERS.len()
            layout=DataGridLayout { columns_draggable: true, ..Default::default() }
        >
            <div class="w-full space-y-2.5">
                <DataGridContainer>
                    <DataGridScrollArea>
                        <DataGridTableDnd on_drag_end=move_column />
                    </DataGridScrollArea>
                </DataGridContainer>
                <DataGridPagination />
            </div>
        </DataGrid>
    }
}
