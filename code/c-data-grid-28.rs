use leptos::leptos_dom::helpers::TimeoutHandle;
use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;
use std::time::Duration;

#[derive(Clone, PartialEq)]
struct User {
    id: String,
    name: &'static str,
    avatar: &'static str,
    email: String,
    status: &'static str,
    balance: f64,
}

const AVATARS: [&str; 6] = [
    "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80",
    "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
    "https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80",
    "https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80",
    "https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80",
    "https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80",
];

const NAMES: [&str; 10] = [
    "Alex Johnson",
    "Sarah Chen",
    "Michael Rodriguez",
    "Emma Wilson",
    "David Kim",
    "Aron Thompson",
    "James Brown",
    "Maria Garcia",
    "Nick Johnson",
    "Liam Thompson",
];

const STATUSES: [&str; 3] = ["Active", "Inactive", "Pending"];
const TOTAL_SERVER_RECORDS: usize = 200;
const PAGE_SIZE: usize = 20;

fn initials(name: &str) -> String {
    name.split(' ').filter_map(|word| word.chars().next()).collect()
}

fn money(amount: f64) -> String {
    let format = NumberFormat { minimum_fraction_digits: Some(2), ..Default::default() };
    format.format(amount, "en-US")
}

/// Spreads the amounts without a random generator: the server and the browser must agree.
fn balance(index: usize) -> f64 {
    let part = (index * 7919 % 10007) as f64 / 10007.0;
    ((part * 9000.0 + 1000.0) * 100.0).round() / 100.0
}

fn user(index: usize) -> User {
    let name = NAMES[index % NAMES.len()];
    User {
        id: (index + 1).to_string(),
        name,
        avatar: AVATARS[index % AVATARS.len()],
        email: format!("{}{index}@company.com", name.to_lowercase().replace(' ', ".")),
        status: STATUSES[index % STATUSES.len()],
        balance: balance(index),
    }
}

fn first_page() -> Vec<User> {
    (0..PAGE_SIZE).map(user).collect()
}

#[component]
pub fn CDataGrid28() -> impl IntoView {
    let columns = vec![
        DataColumn::new("id", |user: &User| user.id.clone())
            .header_view(|column| view! { <DataGridColumnHeader title="#" column=column /> })
            .cell(|row| view! { <span class="text-muted-foreground tabular-nums">{row.original().id.clone()}</span> })
            .size(70.0)
            .sortable(false),
        DataColumn::new("name", |user: &User| user.name)
            .header_view(|column| view! { <DataGridColumnHeader title="User" column=column /> })
            .cell(|row| {
                let User { name, avatar, email, .. } = row.original().clone();
                view! {
                    <div class="flex items-center gap-3">
                        <Avatar class="size-7">
                            <AvatarImage src=avatar alt=name />
                            <AvatarFallback>{initials(name)}</AvatarFallback>
                        </Avatar>
                        <div>
                            <div class="text-foreground font-medium">{name}</div>
                            <div class="text-muted-foreground text-xs">{email}</div>
                        </div>
                    </div>
                }
            })
            .min_size(200.0)
            .auto_size(),
        DataColumn::new("status", |user: &User| user.status)
            .header_view(|column| view! { <DataGridColumnHeader title="Status" column=column /> })
            .cell(|row| match row.original().status {
                "Active" => view! { <Badge variant=BadgeVariant::SuccessOutline>"Active"</Badge> },
                "Inactive" => view! { <Badge variant=BadgeVariant::InfoOutline>"Inactive"</Badge> },
                _ => view! { <Badge variant=BadgeVariant::WarningOutline>"Pending"</Badge> },
            })
            .size(120.0),
        DataColumn::new("balance", |user: &User| user.balance)
            .header_view(|column| view! { <DataGridColumnHeader title="Balance" column=column /> })
            .cell(|row| view! { <span class="tabular-nums">"$"{money(row.original().balance)}</span> })
            .size(140.0),
    ];
    let users = RwSignal::new(first_page());
    let table = DataTable::builder(columns, users).row_id(|user| user.id.clone()).manual_pagination().build();
    let loaded = Memo::new(move |_| users.with(Vec::len));
    let has_more = Memo::new(move |_| loaded.get() < TOTAL_SERVER_RECORDS);
    let fetching = RwSignal::new(false);
    let started = RwSignal::new(0);
    let timer = StoredValue::new(None::<TimeoutHandle>);
    let clear_pending = move || {
        if let Some(timer) = timer.try_update_value(Option::take).flatten() {
            timer.clear();
        }
    };
    on_cleanup(clear_pending);
    let start_over = move |_| {
        clear_pending();
        // First, so that the old area is gone before the shorter list asks it for more rows.
        started.update(|times| *times += 1);
        table.sorting().set(Vec::new());
        users.set(first_page());
        fetching.set(false);
    };
    let fetch_more = move |()| {
        if fetching.get_untracked() || !has_more.get_untracked() {
            return;
        }
        clear_pending();
        fetching.set(true);
        let receive = move || {
            users.update(|users| users.extend((users.len()..users.len() + PAGE_SIZE).map(user)));
            fetching.set(false);
            timer.set_value(None);
        };
        timer.set_value(set_timeout_with_handle(receive, Duration::from_millis(800)).ok());
    };
    view! {
        <DataGrid
            table=table
            record_count=loaded
            layout=DataGridLayout { columns_resizable: true, header_sticky: true, ..Default::default() }
            classes=DataGridClasses {
                header_sticky: "sticky top-0 z-10 bg-muted/90 backdrop-blur-xs".into(),
                ..Default::default()
            }
        >
            <Card class="w-full gap-0 p-0">
                <CardHeader class="flex items-center justify-between gap-3 px-4 py-2">
                    <div class="flex items-center gap-2">
                        <Icon icon=lucide::CLOUD_DOWNLOAD_ICON class="text-muted-foreground size-4" />
                        <span class="text-foreground text-sm font-medium">"Remote Data"</span>
                        <Badge variant=BadgeVariant::Secondary size=BadgeSize::Sm>
                            {loaded}
                            " / "
                            {TOTAL_SERVER_RECORDS}
                        </Badge>
                    </div>
                    <CardAction class="flex items-center gap-2">
                        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on:click=start_over>
                            <Icon icon=lucide::REFRESH_CW_ICON class="size-4" />
                            "Start over"
                        </Button>
                        <Button
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Icon
                            class="size-8"
                            attr:aria-label="Download snapshot"
                            attr:title="Download snapshot"
                        >
                            <Icon icon=lucide::DOWNLOAD_ICON class="size-4" />
                        </Button>
                    </CardAction>
                </CardHeader>
                <CardContent class="border-t p-0">
                    // Starting over rebuilds the area, which puts it back at the top.
                    {move || {
                        started.track();
                        view! {
                            <DataGridScrollArea class="h-[480px]">
                                <DataGridTableVirtual
                                    estimate_size=57.0
                                    on_fetch_more=fetch_more
                                    is_fetching_more=fetching
                                    has_more=has_more
                                />
                            </DataGridScrollArea>
                        }
                    }}
                </CardContent>
            </Card>
        </DataGrid>
    }
}
