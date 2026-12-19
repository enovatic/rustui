use leptos::prelude::*;
use rustui::*;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq)]
struct User {
    id: &'static str,
    name: &'static str,
    avatar: &'static str,
    email: &'static str,
    flag: &'static str,
    location: &'static str,
}

const USERS: [User; 6] = [
    User {
        id: "1",
        name: "Alex Johnson",
        avatar: "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80",
        email: "alex@apple.com",
        flag: "us",
        location: "United States",
    },
    User {
        id: "2",
        name: "Sarah Chen",
        avatar: "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
        email: "sarah@openai.com",
        flag: "gb",
        location: "United Kingdom",
    },
    User {
        id: "3",
        name: "Michael Rodriguez",
        avatar: "https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80",
        email: "michael@meta.com",
        flag: "ca",
        location: "Canada",
    },
    User {
        id: "4",
        name: "Emma Wilson",
        avatar: "https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80",
        email: "emma@tesla.com",
        flag: "au",
        location: "Australia",
    },
    User {
        id: "5",
        name: "David Kim",
        avatar: "https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80",
        email: "david@sap.com",
        flag: "de",
        location: "Germany",
    },
    User {
        id: "6",
        name: "Aron Thompson",
        avatar: "https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80",
        email: "aron@keenthemes.com",
        flag: "my",
        location: "Malaysia",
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
pub fn CDataGrid14() -> impl IntoView {
    let columns = vec![
        DataColumn::display("drag").cell(|_: DataRow<User>| view! { <DataGridTableDndRowHandle /> }).size(30.0),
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
            .size(170.0)
            .hideable(false),
        DataColumn::new("email", |user: &User| user.email)
            .header("Email")
            .cell(|row| {
                let email = row.original().email;
                view! {
                    <a href=format!("mailto:{email}") class="hover:text-primary text-truncate hover:underline">
                        {email}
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
                        <img
                            src=format!("https://flagcdn.com/{}.svg", user.flag.to_lowercase())
                            alt=user.flag
                            class="size-4 rounded-full object-cover"
                        />
                        <div class="text-foreground font-medium">{user.location}</div>
                    </div>
                }
            })
            .size(170.0)
            .cell_class("text-start"),
    ];
    let users = RwSignal::new(USERS.to_vec());
    let table = DataTable::builder(columns, users).row_id(|user| user.id.to_string()).manual_pagination().build();
    let ids =
        Signal::derive(move || users.with(|users| users.iter().map(|user| user.id.to_string()).collect::<Vec<_>>()));
    let move_row = move |event: DragEvent| {
        users.update(|users| {
            if let Some(moved) = reorder(users, &event, |user| user.id) {
                *users = moved;
            }
        });
    };
    // La ligne suit le pointeur dans les deux sens.
    let follow_pointer: DragModifier = Arc::new(|shift, _| shift);
    view! {
        <DataGrid
            table=table
            record_count=USERS.len()
            layout=DataGridLayout { rows_draggable: true, ..Default::default() }
        >
            <div class="w-full space-y-2.5">
                <DataGridContainer>
                    <DataGridScrollArea>
                        <DataGridTableDndRows on_drag_end=move_row row_ids=ids modifiers=vec![follow_pointer] />
                    </DataGridScrollArea>
                </DataGridContainer>
                <DataGridPagination />
            </div>
        </DataGrid>
    }
}
