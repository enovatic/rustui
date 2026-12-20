use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[derive(Clone, Copy, PartialEq)]
struct Staff {
    id: &'static str,
    name: &'static str,
    email: &'static str,
    avatar: &'static str,
    role: &'static str,
    priority: &'static str,
    status: &'static str,
    availability: &'static str,
    location: &'static str,
    flag: &'static str,
}

const STAFF: [Staff; 12] = [
    Staff {
        id: "1",
        name: "Alex Johnson",
        email: "alex@apple.com",
        avatar: "1535713875002-d1d0cf377fde",
        role: "Product Manager",
        priority: "urgent",
        status: "active",
        availability: "online",
        location: "United States",
        flag: "us",
    },
    Staff {
        id: "2",
        name: "Sarah Chen",
        email: "sarah@openai.com",
        avatar: "1519699047748-de8e457a634e",
        role: "Data Scientist",
        priority: "high",
        status: "active",
        availability: "away",
        location: "United Kingdom",
        flag: "gb",
    },
    Staff {
        id: "3",
        name: "Michael Rodriguez",
        email: "michael@meta.com",
        avatar: "1584308972272-9e4e7685e80f",
        role: "Designer",
        priority: "medium",
        status: "invited",
        availability: "busy",
        location: "Canada",
        flag: "ca",
    },
    Staff {
        id: "4",
        name: "Emma Wilson",
        email: "emma@tesla.com",
        avatar: "1485893086445-ed75865251e0",
        role: "Developer",
        priority: "low",
        status: "suspended",
        availability: "offline",
        location: "Australia",
        flag: "au",
    },
    Staff {
        id: "5",
        name: "David Kim",
        email: "david@sap.com",
        avatar: "1607990281513-2c110a25bd8c",
        role: "Developer",
        priority: "high",
        status: "active",
        availability: "online",
        location: "Germany",
        flag: "de",
    },
    Staff {
        id: "6",
        name: "Aron Thompson",
        email: "aron@keenthemes.com",
        avatar: "1527980965255-d3b416303d12",
        role: "Designer",
        priority: "medium",
        status: "active",
        availability: "away",
        location: "Malaysia",
        flag: "my",
    },
    Staff {
        id: "7",
        name: "James Brown",
        email: "james@bbva.es",
        avatar: "1543299750-19d1d6297053",
        role: "Product Manager",
        priority: "low",
        status: "invited",
        availability: "busy",
        location: "Spain",
        flag: "es",
    },
    Staff {
        id: "8",
        name: "Maria Garcia",
        email: "maria@sony.jp",
        avatar: "1620075225255-8c2051b6c015",
        role: "Data Scientist",
        priority: "urgent",
        status: "active",
        availability: "offline",
        location: "Japan",
        flag: "jp",
    },
    Staff {
        id: "9",
        name: "Nick Johnson",
        email: "nick@lvmh.fr",
        avatar: "1485206412256-701ccc5b93ca",
        role: "Developer",
        priority: "medium",
        status: "active",
        availability: "online",
        location: "France",
        flag: "fr",
    },
    Staff {
        id: "10",
        name: "Liam Thompson",
        email: "liam@eni.it",
        avatar: "1542595913-85d69b0edbaf",
        role: "Designer",
        priority: "low",
        status: "suspended",
        availability: "away",
        location: "Italy",
        flag: "it",
    },
    Staff {
        id: "11",
        name: "Olivia Martinez",
        email: "olivia@vale.br",
        avatar: "1534528741775-53994a69daeb",
        role: "Data Scientist",
        priority: "high",
        status: "active",
        availability: "busy",
        location: "Brazil",
        flag: "br",
    },
    Staff {
        id: "12",
        name: "Ethan Park",
        email: "ethan@tata.in",
        avatar: "1506794778202-cad84cf45f1d",
        role: "Product Manager",
        priority: "medium",
        status: "invited",
        availability: "online",
        location: "India",
        flag: "in",
    },
];

/// Valeur, libellé et couleur, dans l'ordre du tri.
type Tones = &'static [(&'static str, &'static str, &'static str)];

const STATUSES: Tones = &[
    ("active", "Active", "bg-emerald-500"),
    ("invited", "Invited", "bg-sky-500"),
    ("suspended", "Suspended", "bg-rose-500"),
];

const AVAILABILITIES: Tones = &[
    ("online", "Online", "bg-emerald-500"),
    ("away", "Away", "bg-amber-500"),
    ("busy", "Busy", "bg-rose-500"),
    ("offline", "Offline", "bg-zinc-400"),
];

const PRIORITIES: Tones = &[
    ("low", "Low", "text-emerald-500!"),
    ("medium", "Medium", "text-yellow-500!"),
    ("high", "High", "text-orange-500!"),
    ("urgent", "Urgent", "text-rose-500!"),
];

const ROLES: [&str; 4] = ["Product Manager", "Data Scientist", "Designer", "Developer"];

/// Rang, libellé et couleur d'une valeur dans sa table.
fn tone(table: Tones, value: &str) -> (usize, &'static str, &'static str) {
    let rank = table.iter().position(|(entry, _, _)| *entry == value).expect("valeur inconnue");
    let (_, label, color) = table[rank];
    (rank, label, color)
}

#[component]
fn Dot(class: &'static str) -> impl IntoView {
    view! { <span class=cn!("size-2 shrink-0 rounded-full", class) /> }
}

#[component]
fn Star(#[prop(into)] class: String) -> impl IntoView {
    view! { <Icon icon=lucide::STAR_ICON class=cn!("shrink-0 **:text-inherit!", class) /> }
}

#[component]
fn Flag(code: &'static str) -> impl IntoView {
    view! {
        <img
            src=format!("https://flagcdn.com/{code}.svg")
            alt=""
            class="size-4 shrink-0 rounded-full object-cover"
        />
    }
}

/// Un choix par son nom, plusieurs par leurs marques empilées et leur nombre.
fn stacked(
    options: &[FilterOption],
    empty: &'static str,
    mark: impl Fn(&FilterOption) -> AnyView,
    stacked_mark: impl Fn(&FilterOption) -> AnyView,
) -> AnyView {
    match options {
        [] => empty.into_any(),
        [only] => view! {
            <span class="flex items-center gap-1.5">
                {mark(only)}
                {only.label.clone()}
            </span>
        }
        .into_any(),
        many => {
            let marks = many.iter().take(4).map(stacked_mark).collect_view();
            view! {
                <span class="flex items-center gap-1.5">
                    <span class="flex items-center">{marks}</span>
                    <span class="text-muted-foreground text-xs tabular-nums">{many.len()}</span>
                </span>
            }
            .into_any()
        }
    }
}

fn stacked_dots(options: &[FilterOption], table: Tones, empty: &'static str) -> AnyView {
    stacked(
        options,
        empty,
        |option| view! { <Dot class=tone(table, &option.value).2 /> }.into_any(),
        |option| {
            let color = tone(table, &option.value).2;
            view! { <span class=cn!("ring-background -ml-1 size-2.5 rounded-full ring-2 first:ml-0", color) /> }
                .into_any()
        },
    )
}

/// Des étoiles plutôt que des pastilles : une priorité ne doit pas se lire comme un état.
fn stacked_stars(options: &[FilterOption]) -> AnyView {
    let color = |option: &FilterOption| tone(PRIORITIES, &option.value).2;
    stacked(
        options,
        "any priority",
        |option| view! { <Star class=cn!("size-3.5", color(option)) /> }.into_any(),
        |option| view! { <Star class=cn!("-ml-0.5 size-3.5 first:ml-0", color(option)) /> }.into_any(),
    )
}

/// Un champ par colonne : chaque puce réduit quelque chose que le tableau affiche.
fn schema() -> Vec<FilterField> {
    let select = |id: &str, label: &str| {
        FilterField::new(id, label).value_type(FilterValueType::Select).default_operator("is_any_of")
    };
    let dots = |table: Tones| {
        table
            .iter()
            .map(|&(value, label, color)| FilterOption::new(value, label).icon(move || view! { <Dot class=color /> }))
    };
    let stars = PRIORITIES.iter().map(|&(value, label, color)| {
        FilterOption::new(value, label).icon(move || view! { <Star class=cn!("size-3.5", color) /> })
    });
    let countries = STAFF.map(|person| {
        FilterOption::new(person.location, person.location).icon(move || view! { <Flag code=person.flag /> })
    });
    vec![
        FilterField::new("staff", "Staff").icon(|| view! { <Icon icon=lucide::USER_ROUND_ICON /> }),
        select("role", "Occupation")
            .options(ROLES.map(|role| FilterOption::new(role, role)))
            .searchable(false)
            .icon(|| view! { <Icon icon=lucide::BRIEFCASE_BUSINESS_ICON /> }),
        select("priority", "Priority")
            .options(stars)
            .placeholder("Search priority...")
            .render_value(|display| stacked_stars(&display.options))
            .icon(|| view! { <Icon icon=lucide::STAR_ICON /> }),
        select("status", "Status")
            .options(dots(STATUSES))
            .searchable(false)
            .render_value(|display| stacked_dots(&display.options, STATUSES, "any status"))
            .icon(|| view! { <Icon icon=lucide::CIRCLE_DOT_ICON /> }),
        select("availability", "Availability")
            .options(dots(AVAILABILITIES))
            .searchable(false)
            .render_value(|display| stacked_dots(&display.options, AVAILABILITIES, "any availability"))
            .icon(|| view! { <Icon icon=lucide::WIFI_ICON /> }),
        select("location", "Location")
            .options(countries)
            .placeholder("Search locations...")
            .sort_selected(FilterSortSelected::Label)
            .icon(|| view! { <Icon icon=lucide::GLOBE_ICON /> }),
    ]
}

/// Ce qu'un champ lit dans une ligne. La colonne « Staff » affiche aussi l'adresse : on cherche dans les deux.
fn read_field(person: &Staff, field: &str) -> String {
    match field {
        "staff" => format!("{} {}", person.name, person.email),
        "role" => person.role.into(),
        "priority" => person.priority.into(),
        "status" => person.status.into(),
        "availability" => person.availability.into(),
        "location" => person.location.into(),
        _ => String::new(),
    }
}

fn matches_rule(person: &Staff, rule: &FilterRule) -> bool {
    let actual = read_field(person, &rule.path[0]);
    let expected = rule.value.to_strings();
    let (text, needle) = (actual.to_lowercase(), rule.value.to_string().to_lowercase());
    let kept = match rule.operator.as_str() {
        "empty" => actual.is_empty(),
        "not_empty" => !actual.is_empty(),
        // Une règle sans valeur n'est pas finie : elle laisse tout passer.
        _ if expected.is_empty() => return true,
        "contains" => text.contains(&needle),
        "not_contains" => !text.contains(&needle),
        "starts_with" => text.starts_with(&needle),
        "ends_with" => text.ends_with(&needle),
        "is" | "is_any_of" => expected.contains(&actual),
        "is_not" | "is_none_of" => !expected.contains(&actual),
        _ => true,
    };
    kept != rule.negated
}

/// La requête est un arbre : une courte fonction récursive suffit à l'appliquer, groupes compris.
fn matches(person: &Staff, group: &FilterGroup) -> bool {
    let test = |node: &FilterNode| match node {
        FilterNode::Rule(rule) => matches_rule(person, rule),
        FilterNode::Group(group) => matches(person, group),
    };
    match group.combinator {
        _ if group.rules.is_empty() => true,
        FilterCombinator::And => group.rules.iter().all(test),
        FilterCombinator::Or => group.rules.iter().any(test),
    }
}

fn initials(name: &str) -> String {
    name.split(' ').filter_map(|word| word.chars().next()).collect()
}

fn columns() -> Vec<DataColumn<Staff>> {
    let rank = |table: Tones, value: &str| tone(table, value).0 as f64;
    vec![
        DataColumn::new("name", |person: &Staff| person.name)
            .header_view(|column| view! { <DataGridColumnHeader title="Staff" column=column /> })
            .cell(|row| {
                let Staff { name, email, avatar, .. } = *row.original();
                let photo = format!("https://images.unsplash.com/photo-{avatar}?w=96&h=96&dpr=2&q=80");
                view! {
                    <div class="flex items-center gap-2.5">
                        <Avatar class="size-8 shrink-0">
                            <AvatarImage src=photo alt=name />
                            <AvatarFallback>{initials(name)}</AvatarFallback>
                        </Avatar>
                        <div class="min-w-0">
                            <div class="text-foreground truncate font-medium">{name}</div>
                            <div class="text-muted-foreground truncate text-xs">{email}</div>
                        </div>
                    </div>
                }
            })
            .size(200.0),
        DataColumn::new("role", |person: &Staff| person.role)
            .header_view(|column| view! { <DataGridColumnHeader title="Occupation" column=column /> })
            .cell(|row| view! { <span class="whitespace-nowrap">{row.original().role}</span> })
            .size(155.0),
        // Ces trois colonnes se trient par rang : par ordre alphabétique, « High » passerait avant « Low ».
        DataColumn::new("priority", move |person: &Staff| rank(PRIORITIES, person.priority))
            .header_view(|column| view! { <DataGridColumnHeader title="Priority" column=column /> })
            .cell(|row| {
                let (_, label, color) = tone(PRIORITIES, row.original().priority);
                view! {
                    <span class="flex items-center gap-1.5">
                        <Star class=cn!("size-3.5", color) />
                        {label}
                    </span>
                }
            })
            .size(110.0),
        DataColumn::new("status", move |person: &Staff| rank(STATUSES, person.status))
            .header_view(|column| view! { <DataGridColumnHeader title="Status" column=column /> })
            .cell(|row| {
                let (_, label, color) = tone(STATUSES, row.original().status);
                view! {
                    <Badge variant=BadgeVariant::Outline class="gap-1.5">
                        <Dot class=color />
                        {label}
                    </Badge>
                }
            })
            .size(110.0),
        DataColumn::new("availability", move |person: &Staff| rank(AVAILABILITIES, person.availability))
            .header_view(|column| view! { <DataGridColumnHeader title="Availability" column=column /> })
            .cell(|row| {
                let (_, label, color) = tone(AVAILABILITIES, row.original().availability);
                view! {
                    <span class="flex items-center gap-1.5">
                        <Dot class=color />
                        {label}
                    </span>
                }
            })
            .size(115.0),
        DataColumn::new("location", |person: &Staff| person.location)
            .header_view(|column| view! { <DataGridColumnHeader title="Location" column=column /> })
            .cell(|row| {
                let Staff { flag, location, .. } = *row.original();
                view! {
                    <span class="flex items-center gap-1.5">
                        <Flag code=flag />
                        {location}
                    </span>
                }
            })
            .size(140.0),
    ]
}

#[component]
pub fn CFilters7() -> impl IntoView {
    let query = RwSignal::new(FilterQuery::new([
        FilterRule::new("seed-1", ["status"], "is_any_of").value(vec!["active", "invited"])
    ]));
    let rows = Memo::new(move |_| {
        query.with(|query| STAFF.into_iter().filter(|person| matches(person, query)).collect::<Vec<_>>())
    });
    let table = DataTable::builder(columns(), rows)
        .row_id(|person| person.id.to_string())
        .page_size(5)
        .sorted_by(ColumnSort::asc("name"))
        .build();
    let filter = move |change: FilterChange| {
        query.set(change.query);
        // Une requête plus étroite peut laisser la page affichée après la dernière.
        table.pagination().update(|pagination| pagination.page = 0);
    };
    view! {
        <DataGrid
            table=table
            record_count=Signal::derive(move || rows.with(Vec::len))
            empty_message=|| "No staff match these filters"
            layout=DataGridLayout { dense: true, ..Default::default() }
        >
            <Card class="w-full gap-0 py-0">
                <div class="border-b p-3">
                    <Filters fields=schema() query=query on_query_change=filter show_clear=true />
                </div>
                <DataGridContainer>
                    <DataGridScrollArea>
                        <DataGridTable />
                    </DataGridScrollArea>
                </DataGridContainer>
                <div class="border-t p-3">
                    // Une seule rangée, même dans une carte étroite.
                    <DataGridPagination
                        sizes=vec![5, 10, 25]
                        class="flex-row py-0 **:order-none! *:py-0! *:last:flex-row!"
                    />
                </div>
            </Card>
        </DataGrid>
    }
}
