use leptos::prelude::*;
use leptos::web_sys::HtmlImageElement;
use rustui::*;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Department,
    Team,
    Member,
}

#[derive(Clone, Copy, PartialEq)]
struct Unit {
    id: &'static str,
    name: &'static str,
    kind: Kind,
    role: &'static str,
    active: bool,
    avatar: &'static str,
    flag: &'static str,
    location: &'static str,
    children: &'static [Unit],
}

const fn group(id: &'static str, name: &'static str, kind: Kind, children: &'static [Unit]) -> Unit {
    Unit { id, name, kind, role: "", active: true, avatar: "", flag: "", location: "", children }
}

const fn member(
    id: &'static str,
    name: &'static str,
    role: &'static str,
    active: bool,
    avatar: &'static str,
    flag: &'static str,
    location: &'static str,
) -> Unit {
    Unit { id, name, kind: Kind::Member, role, active, avatar, flag, location, children: &[] }
}

static COMPANY: [Unit; 5] = [
    group(
        "eng",
        "Engineering",
        Kind::Department,
        &[
            group(
                "eng-platform",
                "Platform",
                Kind::Team,
                &[
                    member(
                        "eng-platform-1",
                        "Alex Johnson",
                        "Staff Engineer",
                        true,
                        "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80",
                        "us",
                        "United States",
                    ),
                    member(
                        "eng-platform-2",
                        "Sarah Chen",
                        "Senior Engineer",
                        true,
                        "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
                        "gb",
                        "United Kingdom",
                    ),
                    member(
                        "eng-platform-3",
                        "Michael Rodriguez",
                        "Frontend Engineer",
                        false,
                        "https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80",
                        "ca",
                        "Canada",
                    ),
                ],
            ),
            group(
                "eng-mobile",
                "Mobile",
                Kind::Team,
                &[
                    member(
                        "eng-mobile-1",
                        "Emma Wilson",
                        "iOS Engineer",
                        true,
                        "https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80",
                        "au",
                        "Australia",
                    ),
                    member(
                        "eng-mobile-2",
                        "David Kim",
                        "Android Engineer",
                        true,
                        "https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80",
                        "de",
                        "Germany",
                    ),
                ],
            ),
        ],
    ),
    group(
        "design",
        "Design",
        Kind::Department,
        &[
            group(
                "design-product",
                "Product Design",
                Kind::Team,
                &[
                    member(
                        "design-product-1",
                        "Aron Thompson",
                        "Design Lead",
                        true,
                        "https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80",
                        "my",
                        "Malaysia",
                    ),
                    member(
                        "design-product-2",
                        "Maria Garcia",
                        "Product Designer",
                        true,
                        "https://images.unsplash.com/photo-1620075225255-8c2051b6c015?w=96&h=96&dpr=2&q=80",
                        "jp",
                        "Japan",
                    ),
                    member(
                        "design-product-3",
                        "James Brown",
                        "UX Researcher",
                        false,
                        "https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80",
                        "es",
                        "Spain",
                    ),
                ],
            ),
            group(
                "design-brand",
                "Brand",
                Kind::Team,
                &[
                    member(
                        "design-brand-1",
                        "Nick Johnson",
                        "Brand Designer",
                        true,
                        "https://images.unsplash.com/photo-1485206412256-701ccc5b93ca?w=96&h=96&dpr=2&q=80",
                        "fr",
                        "France",
                    ),
                    member(
                        "design-brand-2",
                        "Liam Thompson",
                        "Motion Designer",
                        false,
                        "https://images.unsplash.com/photo-1542595913-85d69b0edbaf?w=96&h=96&dpr=2&q=80",
                        "it",
                        "Italy",
                    ),
                ],
            ),
        ],
    ),
    group(
        "marketing",
        "Marketing",
        Kind::Department,
        &[
            group(
                "marketing-growth",
                "Growth",
                Kind::Team,
                &[
                    member(
                        "marketing-growth-1",
                        "Olivia Martin",
                        "Growth Lead",
                        true,
                        "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
                        "us",
                        "United States",
                    ),
                    member(
                        "marketing-growth-2",
                        "Ethan Clark",
                        "Performance Marketer",
                        true,
                        "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80",
                        "ca",
                        "Canada",
                    ),
                ],
            ),
            group(
                "marketing-content",
                "Content",
                Kind::Team,
                &[
                    member(
                        "marketing-content-1",
                        "Sofia Rossi",
                        "Content Lead",
                        true,
                        "https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80",
                        "it",
                        "Italy",
                    ),
                    member(
                        "marketing-content-2",
                        "Lucas Meyer",
                        "Copywriter",
                        false,
                        "https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80",
                        "de",
                        "Germany",
                    ),
                ],
            ),
        ],
    ),
    group(
        "operations",
        "Operations",
        Kind::Department,
        &[
            group(
                "operations-finance",
                "Finance",
                Kind::Team,
                &[
                    member(
                        "operations-finance-1",
                        "Grace Lee",
                        "Finance Lead",
                        true,
                        "https://images.unsplash.com/photo-1620075225255-8c2051b6c015?w=96&h=96&dpr=2&q=80",
                        "kr",
                        "South Korea",
                    ),
                    member(
                        "operations-finance-2",
                        "Daniel Novak",
                        "Accountant",
                        true,
                        "https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80",
                        "cz",
                        "Czechia",
                    ),
                ],
            ),
            group(
                "operations-people",
                "People",
                Kind::Team,
                &[
                    member(
                        "operations-people-1",
                        "Chloe Dubois",
                        "People Lead",
                        true,
                        "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
                        "fr",
                        "France",
                    ),
                    member(
                        "operations-people-2",
                        "Ryan Walsh",
                        "Recruiter",
                        true,
                        "https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80",
                        "ie",
                        "Ireland",
                    ),
                ],
            ),
        ],
    ),
    group(
        "sales",
        "Sales",
        Kind::Department,
        &[group(
            "sales-accounts",
            "Accounts",
            Kind::Team,
            &[
                member(
                    "sales-accounts-1",
                    "Mia Park",
                    "Account Executive",
                    true,
                    "https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80",
                    "kr",
                    "South Korea",
                ),
                member(
                    "sales-accounts-2",
                    "Noah Fischer",
                    "Account Manager",
                    false,
                    "https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80",
                    "at",
                    "Austria",
                ),
            ],
        )],
    ),
];

impl Unit {
    /// Missing on departments and teams: they sort last.
    fn own<T>(self, value: T) -> Option<T> {
        (self.kind == Kind::Member).then_some(value)
    }

    fn initials(self) -> String {
        self.name.split(' ').filter_map(|word| word.chars().next()).collect()
    }

    fn flag_url(self) -> String {
        format!("https://flagcdn.com/{}.svg", self.flag)
    }
}

/// Collapsed rows are not in the page, so their images would load, and pop in, only when a branch opens.
/// Loading them once beforehand keeps the opening steady.
fn load_images(units: &[Unit]) {
    for unit in units {
        if unit.kind == Kind::Member
            && let (Ok(avatar), Ok(flag)) = (HtmlImageElement::new(), HtmlImageElement::new())
        {
            avatar.set_src(unit.avatar);
            flag.set_src(&unit.flag_url());
        }
        load_images(unit.children);
    }
}

#[component]
pub fn CDataGrid30() -> impl IntoView {
    Effect::new(|| load_images(&COMPANY));
    let columns = vec![
        DataColumn::new("name", |unit: &Unit| unit.name)
            .header_view(|column| view! { <DataGridColumnHeader title="Name" column=column /> })
            .cell(|row| {
                let unit = *row.original();
                let name = if unit.kind == Kind::Member {
                    view! {
                        <Avatar class="size-6">
                            <AvatarImage src=unit.avatar alt=unit.name />
                            <AvatarFallback>{unit.initials()}</AvatarFallback>
                        </Avatar>
                        <a href="#" class="text-foreground hover:text-primary font-medium">{unit.name}</a>
                    }
                    .into_any()
                } else {
                    view! { <span class="text-foreground font-medium">{unit.name}</span> }.into_any()
                };
                view! {
                    <div class="flex items-center gap-1">
                        <DataGridTableRowExpand row=row class="-ms-1.5 -me-1" />
                        {name}
                    </div>
                }
            })
            .min_size(260.0)
            .hideable(false)
            .auto_size(),
        DataColumn::new("role", |unit: &Unit| unit.own(unit.role))
            .header_view(|column| view! { <DataGridColumnHeader title="Role" column=column /> })
            .cell(|row| {
                let unit = *row.original();
                let role = match unit.kind {
                    Kind::Department => "Department",
                    Kind::Team => "Team",
                    Kind::Member => unit.role,
                };
                view! { <div class="text-muted-foreground">{role}</div> }
            })
            .size(180.0),
        DataColumn::new("location", |unit: &Unit| unit.own(unit.location))
            .header_view(|column| view! { <DataGridColumnHeader title="Location" column=column /> })
            .cell(|row| {
                let unit = *row.original();
                if unit.kind == Kind::Member {
                    view! {
                        <div class="flex items-center gap-1.5">
                            <img src=unit.flag_url() alt=unit.flag class="size-4 rounded-full object-cover" />
                            <div class="text-foreground font-medium">{unit.location}</div>
                        </div>
                    }
                    .into_any()
                } else {
                    view! { <span class="text-muted-foreground">"-"</span> }.into_any()
                }
            })
            .size(180.0),
        DataColumn::new("status", |unit: &Unit| if unit.active { "active" } else { "inactive" })
            .header_view(|column| view! { <DataGridColumnHeader title="Status" column=column /> })
            .cell(|row| {
                let (variant, label) = if row.original().active {
                    (BadgeVariant::SuccessOutline, "Active")
                } else {
                    (BadgeVariant::WarningOutline, "Inactive")
                };
                view! { <Badge variant=variant>{label}</Badge> }
            })
            .size(130.0),
    ];
    let table = DataTable::builder(columns, COMPANY.to_vec())
        .row_id(|unit| unit.id.to_string())
        .sub_rows(|unit| unit.children.to_vec())
        .page_size(4)
        .expanded(Expanded::rows(["eng", "eng-platform"]))
        .keep_children_with_parent()
        .build();
    let layout = DataGridLayout {
        columns_resizable: true,
        columns_movable: true,
        columns_visibility: true,
        ..Default::default()
    };
    view! {
        <DataGrid table=table record_count=COMPANY.len() layout=layout>
            <div class="w-full space-y-2.5">
                <Card class="overflow-hidden p-0">
                    <DataGridContainer>
                        <DataGridScrollArea>
                            <DataGridTable />
                        </DataGridScrollArea>
                    </DataGridContainer>
                </Card>
                <DataGridPagination sizes=vec![4, 8, 16] />
            </div>
        </DataGrid>
    }
}
