use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq)]
struct User {
    id: &'static str,
    name: &'static str,
    availability: &'static str,
    avatar: &'static str,
    status: &'static str,
    flag: &'static str,
    email: &'static str,
    company: &'static str,
    role: &'static str,
    joined: &'static str,
    location: &'static str,
    balance: f64,
}

const USERS: [User; 12] = [
    User {
        id: "1",
        name: "Alex Johnson",
        availability: "online",
        avatar: "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80",
        status: "Active",
        flag: "us",
        email: "alex@apple.com",
        company: "Apple",
        role: "CEO",
        joined: "Jan, 2024",
        location: "United States",
        balance: 5143.03,
    },
    User {
        id: "2",
        name: "Sarah Chen",
        availability: "away",
        avatar: "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
        status: "Inactive",
        flag: "gb",
        email: "sarah@openai.com",
        company: "OpenAI",
        role: "CTO",
        joined: "Mar, 2023",
        location: "United Kingdom",
        balance: 4321.87,
    },
    User {
        id: "3",
        name: "Michael Rodriguez",
        availability: "busy",
        avatar: "https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80",
        status: "Blocked",
        flag: "ca",
        email: "michael@meta.com",
        company: "Meta",
        role: "Designer",
        joined: "Jun, 2022",
        location: "Canada",
        balance: 7654.98,
    },
    User {
        id: "4",
        name: "Emma Wilson",
        availability: "offline",
        avatar: "https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80",
        status: "Inactive",
        flag: "au",
        email: "emma@tesla.com",
        company: "Tesla",
        role: "Developer",
        joined: "Sep, 2024",
        location: "Australia",
        balance: 3456.45,
    },
    User {
        id: "5",
        name: "David Kim",
        availability: "online",
        avatar: "https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80",
        status: "Active",
        flag: "de",
        email: "david@sap.com",
        company: "SAP",
        role: "Lawyer",
        joined: "Nov, 2023",
        location: "Germany",
        balance: 9876.54,
    },
    User {
        id: "6",
        name: "Aron Thompson",
        availability: "away",
        avatar: "https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80",
        status: "Pending",
        flag: "my",
        email: "aron@keenthemes.com",
        company: "Keenthemes",
        role: "Director",
        joined: "Feb, 2022",
        location: "Malaysia",
        balance: 6214.22,
    },
    User {
        id: "7",
        name: "James Brown",
        availability: "busy",
        avatar: "https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80",
        status: "Inactive",
        flag: "es",
        email: "james@bbva.es",
        company: "BBVA",
        role: "Product Manager",
        joined: "Aug, 2024",
        location: "Spain",
        balance: 5321.77,
    },
    User {
        id: "8",
        name: "Maria Garcia",
        availability: "offline",
        avatar: "https://images.unsplash.com/photo-1620075225255-8c2051b6c015?w=96&h=96&dpr=2&q=80",
        status: "Blocked",
        flag: "jp",
        email: "maria@sony.jp",
        company: "Sony",
        role: "Marketing Lead",
        joined: "Dec, 2023",
        location: "Japan",
        balance: 8452.39,
    },
    User {
        id: "9",
        name: "Nick Johnson",
        availability: "online",
        avatar: "https://images.unsplash.com/photo-1485206412256-701ccc5b93ca?w=96&h=96&dpr=2&q=80",
        status: "Pending",
        flag: "fr",
        email: "nick@lvmh.fr",
        company: "LVMH",
        role: "Data Scientist",
        joined: "Apr, 2022",
        location: "France",
        balance: 7345.1,
    },
    User {
        id: "10",
        name: "Liam Thompson",
        availability: "away",
        avatar: "https://images.unsplash.com/photo-1542595913-85d69b0edbaf?w=96&h=96&dpr=2&q=80",
        status: "Inactive",
        flag: "it",
        email: "liam@eni.it",
        company: "ENI",
        role: "Engineer",
        joined: "Jul, 2024",
        location: "Italy",
        balance: 5214.88,
    },
    User {
        id: "11",
        name: "Alex Johnson",
        availability: "busy",
        avatar: "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80",
        status: "Blocked",
        flag: "br",
        email: "alex@vale.br",
        company: "Vale",
        role: "Software Engineer",
        joined: "May, 2023",
        location: "Brazil",
        balance: 9421.5,
    },
    User {
        id: "12",
        name: "Sarah Chen",
        availability: "offline",
        avatar: "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
        status: "Active",
        flag: "in",
        email: "sarah@tata.in",
        company: "Tata",
        role: "Sales Manager",
        joined: "Oct, 2024",
        location: "India",
        balance: 4521.67,
    },
];

const STATUSES: [&str; 4] = ["Active", "Inactive", "Blocked", "Pending"];

impl User {
    fn initials(self) -> String {
        self.name.split(' ').filter_map(|word| word.chars().next()).collect()
    }

    /// The search looks at every field.
    fn contains(self, search: &str) -> bool {
        let texts = [
            self.id,
            self.name,
            self.availability,
            self.avatar,
            self.status,
            self.flag,
            self.email,
            self.company,
            self.role,
            self.joined,
            self.location,
            &self.balance.to_string(),
        ];
        texts.join(" ").to_lowercase().contains(&search.to_lowercase())
    }
}

fn actions(id: &'static str) -> impl IntoView {
    let clipboard = use_clipboard(Duration::from_secs(2));
    let copy_id = move |_| {
        clipboard.copy(id);
        toast::success("Employee ID successfully copied").description(id).show();
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Icon).with_class("size-7")>
                <Icon icon=lucide::MORE_HORIZONTAL_ICON />
            </DropdownMenuTrigger>
            <DropdownMenuContent side=Side::Bottom align=Align::Start>
                <DropdownMenuItem>"Edit"</DropdownMenuItem>
                <DropdownMenuItem on:click=copy_id>"Copy ID"</DropdownMenuItem>
                <DropdownMenuSeparator />
                <DropdownMenuItem variant=MenuItemVariant::Destructive>"Delete"</DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

fn columns() -> Vec<DataColumn<User>> {
    vec![
        DataColumn::new("id", |user: &User| user.id)
            .header_view(|_| view! { <DataGridTableRowSelectAll /> })
            .cell(|row| view! { <DataGridTableRowSelect row=row /> })
            .size(35.0)
            .sortable(false)
            .resizable(false),
        DataColumn::new("name", |user: &User| user.name)
            .header_view(|column| view! { <DataGridColumnHeader title="User" visibility=true column=column /> })
            .cell(|row| {
                let user = *row.original();
                view! {
                    <div class="flex items-center gap-3">
                        <Avatar class="size-8">
                            <AvatarImage src=user.avatar alt=user.name />
                            <AvatarFallback>{user.initials()}</AvatarFallback>
                        </Avatar>
                        <div class="space-y-px">
                            <div class="text-foreground font-medium">{user.name}</div>
                            <div class="text-muted-foreground">{user.email}</div>
                        </div>
                    </div>
                }
            })
            .size(260.0)
            .hideable(false)
            .auto_size(),
        DataColumn::new("location", |user: &User| user.location)
            .header_view(|column| view! { <DataGridColumnHeader title="Location" visibility=true column=column /> })
            .cell(|row| {
                let user = *row.original();
                view! {
                    <div class="flex items-center gap-1.5">
                        <img
                            src=format!("https://flagcdn.com/{}.svg", user.flag)
                            alt=user.flag
                            class="size-4 rounded-full object-cover"
                        />
                        <div class="text-foreground font-medium">{user.location}</div>
                    </div>
                }
            })
            .size(150.0)
            .cell_class("text-start"),
        DataColumn::new("role", |user: &User| user.role)
            .header_view(|column| view! { <DataGridColumnHeader title="Role" visibility=true column=column /> })
            .cell(|row| view! { <div class="text-foreground font-medium">{row.original().role}</div> })
            .size(150.0),
        DataColumn::new("joined", |user: &User| user.joined)
            .header_view(|column| view! { <DataGridColumnHeader title="Joined" visibility=true column=column /> })
            .cell(|row| view! { <div class="text-foreground font-medium">{row.original().joined}</div> })
            .size(150.0),
        DataColumn::new("status", |user: &User| user.status)
            .header_view(|column| view! { <DataGridColumnHeader title="Status" visibility=true column=column /> })
            .cell(|row| {
                let (variant, label) = match row.original().status {
                    "Active" => (BadgeVariant::SuccessOutline, "Approved"),
                    "Blocked" => (BadgeVariant::DestructiveOutline, "Blocked"),
                    "Inactive" => (BadgeVariant::InfoOutline, "Inactive"),
                    _ => (BadgeVariant::WarningOutline, "Pending"),
                };
                view! { <Badge variant=variant>{label}</Badge> }
            })
            .size(100.0),
        DataColumn::display("actions")
            .cell(|row: DataRow<User>| actions(row.original().id))
            .size(60.0)
            .sortable(false)
            .hideable(false)
            .resizable(false),
    ]
}

#[component]
pub fn CDataGrid22() -> impl IntoView {
    let search = RwSignal::new(String::new());
    let statuses = RwSignal::new(Vec::<&str>::new());
    let choose = move |chosen: bool, status: &'static str| {
        statuses.update(|statuses| {
            statuses.retain(|other| *other != status);
            if chosen {
                statuses.push(status);
            }
        });
    };
    let found = Memo::new(move |_| {
        let (search, statuses) = (search.read(), statuses.read());
        let keep = |user: &User| (statuses.is_empty() || statuses.contains(&user.status)) && user.contains(&search);
        USERS.into_iter().filter(keep).collect::<Vec<_>>()
    });
    let counts = STATUSES.map(|status| (status, USERS.iter().filter(|user| user.status == status).count()));
    let table = DataTable::builder(columns(), found)
        .row_id(|user| user.id.to_string())
        .plain_selection()
        .page_size(5)
        .sorted_by(ColumnSort::desc("name"))
        .build();
    // A new search always starts on the first page, even when it keeps every row.
    Effect::watch(move || (search.get(), statuses.get()), move |_, _, _| table.set_page(0), false);
    let layout = DataGridLayout {
        columns_pinnable: true,
        columns_resizable: true,
        columns_movable: true,
        columns_visibility: true,
        ..Default::default()
    };
    view! {
        <DataGrid table=table record_count=Signal::derive(move || found.read().len()) layout=layout>
            <Card class="w-full gap-3 py-0">
                <CardHeader class="flex items-center justify-between px-3.5 py-2">
                    <div class="flex items-center gap-2.5">
                        <InputGroup class="w-48">
                            <InputGroupAddon align=InputGroupAddonAlign::InlineStart>
                                <Icon icon=lucide::SEARCH_ICON />
                            </InputGroupAddon>
                            <InputGroupInput
                                attr:placeholder="Search..."
                                attr:value=move || search.get()
                                prop:value=move || search.get()
                                on:input=move |ev| search.set(event_target_value(&ev))
                            />
                            {move || {
                                (!search.read().is_empty())
                                    .then(|| {
                                        view! {
                                            <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                                                <InputGroupButton
                                                    attr:aria-label="Copy"
                                                    attr:title="Copy"
                                                    size=InputGroupButtonSize::IconXs
                                                    on:click=move |_| search.set(String::new())
                                                >
                                                    <Icon icon=lucide::XICON />
                                                </InputGroupButton>
                                            </InputGroupAddon>
                                        }
                                    })
                            }}
                        </InputGroup>
                        <Popover>
                            <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                                <Icon icon=lucide::FUNNEL_ICON />
                                "Status"
                                {move || {
                                    let count = statuses.read().len();
                                    (count > 0)
                                        .then(|| {
                                            view! {
                                                <Badge size=BadgeSize::Sm variant=BadgeVariant::InfoOutline>
                                                    {count}
                                                </Badge>
                                            }
                                        })
                                }}
                            </PopoverTrigger>
                            <PopoverContent class="w-40" align=Align::Start>
                                <div class="space-y-3">
                                    <div class="text-muted-foreground text-xs font-medium">"Filters"</div>
                                    <div class="space-y-3">
                                        {counts
                                            .map(|(status, count)| {
                                                view! {
                                                    <div class="flex items-center gap-2.5">
                                                        <Checkbox
                                                            id=status
                                                            checked=Signal::derive(move || statuses.read().contains(&status))
                                                            on_checked_change=move |checked| choose(checked, status)
                                                        />
                                                        <Label
                                                            html_for=status
                                                            class="flex grow items-center justify-between gap-1.5 font-normal"
                                                        >
                                                            {status}
                                                            <span class="text-muted-foreground">{count}</span>
                                                        </Label>
                                                    </div>
                                                }
                                            })
                                            .collect_view()}
                                    </div>
                                </div>
                            </PopoverContent>
                        </Popover>
                    </div>
                    <CardAction>
                        <Button>
                            <Icon icon=lucide::USER_PLUS_ICON />
                            "Add new"
                        </Button>
                    </CardAction>
                </CardHeader>
                <CardContent class="p-0">
                    <Card class="p-0">
                        <DataGridContainer>
                            <DataGridScrollArea>
                                <DataGridTable />
                            </DataGridScrollArea>
                        </DataGridContainer>
                    </Card>
                </CardContent>
                <CardFooter class="border-none bg-transparent! px-3.5 py-2">
                    <DataGridPagination />
                </CardFooter>
            </Card>
        </DataGrid>
    }
}
