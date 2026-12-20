use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

/// Valeur, libellé et couleur, dans l'ordre du pipeline.
const STAGES: [(&str, &str, &str); 5] = [
    ("discovery", "Discovery", "bg-zinc-400"),
    ("evaluation", "Evaluation", "bg-sky-500"),
    ("negotiation", "Negotiation", "bg-amber-500"),
    ("closed-won", "Closed won", "bg-emerald-500"),
    ("closed-lost", "Closed lost", "bg-destructive"),
];

const OWNERS: [(&str, &str, &str); 4] = [
    ("ada", "Ada Lovelace", "1494790108377-be9c29b29330"),
    ("grace", "Grace Hopper", "1438761681033-6461ffad8d80"),
    ("alan", "Alan Turing", "1500648767791-00dcc994a43e"),
    ("barbara", "Barbara Liskov", "1487412720507-e7ab37603c6f"),
];

const REGIONS: [(&str, &str); 3] = [("emea", "EMEA"), ("amer", "AMER"), ("apac", "APAC")];

#[derive(Clone, Copy, PartialEq)]
struct Deal {
    id: &'static str,
    account: &'static str,
    region: &'static str,
    seats: u32,
    stage: &'static str,
    owner: &'static str,
    amount: u32,
}

/// Quatorze affaires, de la plus grosse à la plus petite.
#[rustfmt::skip]
const DEALS: [Deal; 14] = [
    Deal { id: "d-1", account: "Coho Vineyard", region: "emea", seats: 640, stage: "discovery", owner: "grace", amount: 72_000 },
    Deal { id: "d-2", account: "Adatum", region: "emea", seats: 780, stage: "discovery", owner: "ada", amount: 64_000 },
    Deal { id: "d-3", account: "Relecloud", region: "apac", seats: 880, stage: "evaluation", owner: "barbara", amount: 58_000 },
    Deal { id: "d-4", account: "Tailspin Toys", region: "amer", seats: 310, stage: "negotiation", owner: "barbara", amount: 52_000 },
    Deal { id: "d-5", account: "Contoso Group", region: "emea", seats: 140, stage: "negotiation", owner: "grace", amount: 48_000 },
    Deal { id: "d-6", account: "Trey Research", region: "emea", seats: 350, stage: "negotiation", owner: "ada", amount: 44_000 },
    Deal { id: "d-7", account: "Blue Yonder", region: "emea", seats: 410, stage: "closed-lost", owner: "barbara", amount: 37_000 },
    Deal { id: "d-8", account: "Proseware", region: "apac", seats: 220, stage: "closed-won", owner: "alan", amount: 31_000 },
    Deal { id: "d-9", account: "Wingtip Toys", region: "emea", seats: 60, stage: "evaluation", owner: "barbara", amount: 26_500 },
    Deal { id: "d-10", account: "Litware", region: "emea", seats: 500, stage: "negotiation", owner: "grace", amount: 25_000 },
    Deal { id: "d-11", account: "Fourth Coffee", region: "emea", seats: 940, stage: "negotiation", owner: "alan", amount: 21_000 },
    Deal { id: "d-12", account: "Northwind", region: "emea", seats: 620, stage: "evaluation", owner: "ada", amount: 18_000 },
    Deal { id: "d-13", account: "Woodgrove", region: "emea", seats: 1_200, stage: "evaluation", owner: "grace", amount: 15_500 },
    Deal { id: "d-14", account: "Fabrikam", region: "emea", seats: 90, stage: "evaluation", owner: "alan", amount: 9_000 },
];

/// Des mots plus courts pour les quatre comparaisons de ce rapport. Le reste garde son texte.
const COMPACT_OPERATORS: FilterOperatorLabels =
    &[("gt", "over"), ("gte", "at least"), ("lt", "under"), ("lte", "at most")];

fn rank(stage: &str) -> usize {
    STAGES.iter().position(|(value, _, _)| *value == stage).expect("étape inconnue")
}

fn owner(value: &str) -> (&'static str, &'static str) {
    let (_, name, photo) = OWNERS.into_iter().find(|(owner, _, _)| *owner == value).expect("personne inconnue");
    (name, photo)
}

fn region_label(value: &str) -> &'static str {
    REGIONS.into_iter().find(|(region, _)| *region == value).expect("région inconnue").1
}

fn money(amount: f64) -> String {
    NumberFormat::currency("USD").digits(0).format(amount, "en-US")
}

fn count(number: u32) -> String {
    NumberFormat::default().format(number.into(), "en-US")
}

// ------------------------------------------------------------------ la requête, appliquée aux lignes

/// Un chemin descend dans l'affaire : `account`, puis `seats`.
fn read(deal: &Deal, path: &[&str]) -> FilterValue {
    match path {
        ["stage"] => deal.stage.into(),
        ["owner"] => deal.owner.into(),
        ["amount"] => deal.amount.into(),
        ["account", "name"] => deal.account.into(),
        ["account", "region"] => deal.region.into(),
        ["account", "seats"] => deal.seats.into(),
        _ => FilterValue::Empty,
    }
}

/// Rien à tester pour l'instant : pas de valeur, une liste vidée, ou un intervalle à moitié rempli.
fn is_incomplete(operator: &str, value: &FilterValue) -> bool {
    let values = value.to_values();
    !matches!(operator, "empty" | "not_empty") && (values.is_empty() || values.iter().any(FilterValue::is_blank))
}

/// La condition, appliquée à une affaire. Une règle pas encore finie ne rend rien.
fn test(deal: &Deal, path: &[&str], operator: &str, value: &FilterValue) -> Option<bool> {
    if is_incomplete(operator, value) {
        return None;
    }
    let actual = read(deal, path);
    let (text, needle) = (actual.to_string().to_lowercase(), value.to_string().to_lowercase());
    let listed = || value.to_strings().contains(&actual.to_string());
    let number = actual.as_number().unwrap_or(f64::NAN);
    let bound = |at: usize| value.to_values().get(at).and_then(FilterValue::as_number).unwrap_or(f64::NAN);
    let within = || (bound(0)..=bound(1)).contains(&number);
    Some(match operator {
        "is" | "is_any_of" => listed(),
        "is_not" | "is_none_of" => !listed(),
        "contains" => text.contains(&needle),
        "not_contains" => !text.contains(&needle),
        "starts_with" => text.starts_with(&needle),
        "ends_with" => text.ends_with(&needle),
        "eq" => number == bound(0),
        "neq" => number != bound(0),
        "gt" => number > bound(0),
        "gte" => number >= bound(0),
        "lt" => number < bound(0),
        "lte" => number <= bound(0),
        "between" => within(),
        "not_between" => !within(),
        "empty" => text.is_empty(),
        "not_empty" => !text.is_empty(),
        _ => return None,
    })
}

/// La requête est un arbre : chaque groupe s'applique avec son propre lien.
fn matches(deal: &Deal, group: &FilterGroup) -> bool {
    let kept = |node: &FilterNode| match node {
        FilterNode::Rule(rule) => {
            let path = rule.path.iter().map(String::as_str).collect::<Vec<_>>();
            test(deal, &path, &rule.operator, &rule.value).is_none_or(|kept| kept != rule.negated)
        }
        FilterNode::Group(group) => matches(deal, group),
    };
    match group.combinator {
        _ if group.rules.is_empty() => true,
        FilterCombinator::And => group.rules.iter().all(kept),
        FilterCombinator::Or => group.rules.iter().any(kept),
    }
}

// ------------------------------------------------------------------ les valeurs, dessinées dans le constructeur

#[component]
fn Dot(class: &'static str) -> impl IntoView {
    view! { <span class=cn!("size-2 shrink-0 rounded-full", class) /> }
}

/// Décoratif : le nom est toujours écrit à côté.
#[component]
fn Person(owner: (&'static str, &'static str)) -> impl IntoView {
    let (name, photo) = owner;
    let initials = name.split(' ').filter_map(|part| part.chars().next()).collect::<String>();
    view! {
        <Avatar attr:aria-hidden="true" class="size-4.5 shrink-0">
            <AvatarImage src=format!("https://images.unsplash.com/photo-{photo}?w=96&h=96&dpr=2&q=80") alt="" />
            <AvatarFallback class="text-[10px]">{initials.clone()}</AvatarFallback>
        </Avatar>
    }
}

/// Combien d'affaires cette condition garde à elle seule. En rouge si elle n'en garde aucune.
fn reach(path: &'static [&'static str], display: &FilterValueDisplay) -> Option<impl IntoView + use<>> {
    let kept = DEALS.iter().map(|deal| test(deal, path, &display.operator.value, &display.value));
    let hits = kept.collect::<Option<Vec<_>>>()?.into_iter().filter(|kept| *kept).count();
    let class = cn!(
        "shrink-0 text-xs tabular-nums @max-[7rem]/cell:hidden",
        if hits == 0 { "text-destructive" } else { "text-muted-foreground" },
    );
    Some(view! { <span class=class>{hits} "/" {DEALS.len()}</span> })
}

fn stage_value(display: &FilterValueDisplay) -> AnyView {
    let tone = |option: &FilterOption| STAGES[rank(&option.value)].2;
    match display.options.as_slice() {
        [] => "any stage".into_any(),
        [only] => view! {
            <span class="flex min-w-0 items-center gap-1.5">
                <Dot class=tone(only) />
                <span class="truncate">{only.label.clone()}</span>
            </span>
        }
        .into_any(),
        many => {
            let dots = many
                .iter()
                .take(4)
                .map(|option| {
                    let class = cn!("ring-background -ml-1 size-2.5 rounded-full ring-2 first:ml-0", tone(option));
                    view! { <span class=class /> }
                })
                .collect_view();
            view! {
                <span class="flex items-center gap-1.5">
                    <span class="flex items-center">{dots}</span>
                    <span class="text-muted-foreground text-xs tabular-nums">{many.len()}</span>
                </span>
            }
            .into_any()
        }
    }
}

fn owner_value(display: &FilterValueDisplay) -> AnyView {
    let summary = match display.options.as_slice() {
        [] => return "anyone".into_any(),
        [only] => view! { <span class="truncate">{only.label.clone()}</span> }.into_any(),
        many => view! { <span class="text-muted-foreground text-xs tabular-nums">{many.len()}</span> }.into_any(),
    };
    let faces =
        display.options.iter().take(3).map(|option| view! { <Person owner=owner(&option.value) /> }).collect_view();
    view! {
        <span class="flex min-w-0 items-center gap-1.5">
            <AvatarGroup>{faces}</AvatarGroup>
            {summary}
        </span>
    }
    .into_any()
}

/// Le montant, écrit comme dans sa colonne. Un intervalle à moitié rempli montre la borne qu'il a.
fn money_text(display: &FilterValueDisplay) -> String {
    let values = display.value.to_values();
    let bounds = values.iter().filter_map(FilterValue::as_number).map(money).collect::<Vec<_>>();
    match bounds.as_slice() {
        [] => "any amount".into(),
        [from, to] => (display.labels.value_range)(from, to),
        [only, ..] => only.clone(),
    }
}

fn amount_value(display: &FilterValueDisplay) -> AnyView {
    view! {
        <span class="flex min-w-0 items-center gap-1.5">
            <span class="truncate tabular-nums">{money_text(display)}</span>
            {reach(&["amount"], display)}
        </span>
    }
    .into_any()
}

/// Deux régions en toutes lettres, puis le nombre de celles qui restent.
fn region_value(display: &FilterValueDisplay) -> AnyView {
    let labels = display.options.iter().map(|option| option.label.as_str()).collect::<Vec<_>>();
    if labels.is_empty() {
        return "any region".into_any();
    }
    let (shown, rest) = labels.split_at(labels.len().min(2));
    let rest = (!rest.is_empty()).then(|| {
        view! { <span class="text-muted-foreground shrink-0 text-xs tabular-nums">"+" {rest.len()}</span> }
    });
    view! {
        <span class="flex min-w-0 items-center gap-1.5">
            <span class="truncate">{shown.join(", ")}</span>
            {rest}
            {reach(&["account", "region"], display)}
        </span>
    }
    .into_any()
}

/// Les points de suspension disent où le texte peut se trouver : « ...acme... », « acme... » ou « ...acme ».
fn name_value(display: &FilterValueDisplay) -> AnyView {
    let term = display.value.as_str().unwrap_or_default().trim().to_string();
    if term.is_empty() {
        return "any name".into_any();
    }
    let operator = display.operator.value.as_str();
    let loose = matches!(operator, "contains" | "not_contains");
    let ellipsis = |shown: bool| shown.then(|| view! { <span class="text-muted-foreground shrink-0">"..."</span> });
    view! {
        <span class="flex min-w-0 items-center gap-1.5">
            <span class="flex min-w-0 items-center">
                {ellipsis(loose || operator == "ends_with")}
                <span class="truncate">{term}</span>
                {ellipsis(loose || operator == "starts_with")}
            </span>
            {reach(&["account", "name"], display)}
        </span>
    }
    .into_any()
}

/// Un champ par valeur affichée : aucun filtre ne porte sur quelque chose que le tableau ne montre pas.
fn schema() -> Vec<FilterField> {
    vec![
        FilterField::new("stage", "Stage")
            .value_type(FilterValueType::Select)
            .default_operator("is_any_of")
            .options(
                STAGES.map(|(value, label, tone)| {
                    FilterOption::new(value, label).icon(move || view! { <Dot class=tone /> })
                }),
            )
            .render_value(stage_value)
            .icon(|| view! { <Icon icon=lucide::SIGNPOST_ICON /> }),
        FilterField::new("owner", "Owner")
            .value_type(FilterValueType::Select)
            .default_operator("is_any_of")
            .class("w-56")
            .options(OWNERS.map(|(value, name, photo)| {
                FilterOption::new(value, name).icon(move || view! { <Person owner=(name, photo) /> })
            }))
            .pin_selected(true)
            .sort_selected(FilterSortSelected::Label)
            .render_value(owner_value)
            .icon(|| view! { <Icon icon=lucide::USER_ICON /> }),
        FilterField::new("amount", "Amount")
            .value_type(FilterValueType::Number)
            .default_operator("gte")
            .render_value(amount_value)
            .value_text(money_text)
            .icon(|| view! { <Icon icon=lucide::BANKNOTE_ICON /> }),
        FilterField::new("account", "Account").icon(|| view! { <Icon icon=lucide::BUILDING2_ICON /> }).fields([
            FilterField::new("name", "Name").render_value(name_value),
            FilterField::new("region", "Region")
                .value_type(FilterValueType::Select)
                .options(REGIONS.map(|(value, label)| FilterOption::new(value, label)))
                .searchable(false)
                .render_value(region_value),
            // Sans affichage propre, la valeur se tape directement dans la ligne.
            FilterField::new("seats", "Seats").value_type(FilterValueType::Number),
        ]),
    ]
}

/// Une affaire passe par son montant ou par ses postes, pas forcément les deux : il faut un groupe pour le dire.
fn seed() -> FilterQuery {
    FilterQuery::new([
        FilterNode::from(FilterRule::new("seed-1", ["stage"], "is_any_of").value(["evaluation", "negotiation"])),
        FilterNode::from(FilterGroup::nested(
            "seed-group",
            FilterCombinator::Or,
            [
                FilterRule::new("seed-2", ["amount"], "gte").value(25_000),
                FilterRule::new("seed-3", ["account", "seats"], "gte").value(500),
            ],
        )),
        FilterNode::from(FilterRule::new("seed-4", ["account", "region"], "is").value("emea")),
    ])
}

fn columns() -> Vec<DataColumn<Deal>> {
    vec![
        DataColumn::new("account", |deal: &Deal| deal.account)
            .header_view(|column| view! { <DataGridColumnHeader title="Account" column=column /> })
            .cell(|row| {
                let Deal { account, region, .. } = *row.original();
                view! {
                    <div class="min-w-0">
                        <div class="text-foreground truncate font-medium">{account}</div>
                        <div class="text-muted-foreground truncate text-xs">{region_label(region)}</div>
                    </div>
                }
            })
            .size(125.0)
            .header_class("ps-4")
            .cell_class("ps-4"),
        // Triée dans l'ordre du pipeline, pas par ordre alphabétique.
        DataColumn::new("stage", |deal: &Deal| rank(deal.stage) as f64)
            .header_view(|column| view! { <DataGridColumnHeader title="Stage" column=column /> })
            .cell(|row| {
                let (_, label, tone) = STAGES[rank(row.original().stage)];
                view! {
                    <Badge variant=BadgeVariant::Outline class="gap-1.5">
                        <Dot class=tone />
                        {label}
                    </Badge>
                }
            })
            .size(110.0),
        DataColumn::new("owner", |deal: &Deal| owner(deal.owner).0)
            .header_view(|column| view! { <DataGridColumnHeader title="Owner" column=column /> })
            .cell(|row| {
                let owner = owner(row.original().owner);
                view! {
                    <div class="flex items-center gap-1.5">
                        <Person owner=owner />
                        <span class="min-w-0 truncate">{owner.0}</span>
                    </div>
                }
            })
            .size(134.0),
        DataColumn::new("seats", |deal: &Deal| f64::from(deal.seats))
            .header_view(|column| {
                view! { <DataGridColumnHeader title="Seats" column=column class="ms-auto -me-2" /> }
            })
            .cell(|row| view! { <span class="tabular-nums">{count(row.original().seats)}</span> })
            .size(79.0)
            .header_class("text-right rtl:text-left")
            .cell_class("text-right rtl:text-left"),
        DataColumn::new("amount", |deal: &Deal| f64::from(deal.amount))
            .header_view(|column| {
                view! { <DataGridColumnHeader title="Amount" column=column class="ms-auto -me-2" /> }
            })
            .cell(|row| {
                view! { <span class="font-medium tabular-nums">{money(row.original().amount.into())}</span> }
            })
            .size(104.0)
            .header_class("text-right rtl:text-left pe-4")
            .cell_class("text-right rtl:text-left pe-4"),
    ]
}

#[component]
pub fn CFilters10() -> impl IntoView {
    let query = RwSignal::new(seed());
    let rows = Memo::new(move |_| {
        query.with(|query| DEALS.into_iter().filter(|deal| matches(deal, query)).collect::<Vec<_>>())
    });
    let table = DataTable::builder(columns(), rows)
        .row_id(|deal| deal.id.to_string())
        .page_size(5)
        .sorted_by(ColumnSort::desc("amount"))
        .build();
    // Une requête plus étroite peut laisser la page affichée après la dernière.
    let apply = move |next: FilterQuery| {
        query.set(next);
        table.pagination().update(|pagination| pagination.page = 0);
    };
    let deals = move || rows.with(Vec::len);
    // Les totaux portent sur toutes les affaires gardées, pas seulement sur la page affichée.
    let seats = move || count(rows.with(|rows| rows.iter().map(|deal| deal.seats).sum()));
    let amount = move || money(rows.with(|rows| rows.iter().map(|deal| f64::from(deal.amount)).sum()));
    let footer = move || {
        view! {
            <DataGridTableFootRow>
                <DataGridTableFootRowCell col_span=3usize class="ps-4">
                    <span class="text-muted-foreground">"Filtered total"</span>
                </DataGridTableFootRowCell>
                <DataGridTableFootRowCell class="text-right font-medium tabular-nums rtl:text-left">
                    {seats}
                </DataGridTableFootRowCell>
                <DataGridTableFootRowCell class="text-right font-medium tabular-nums rtl:text-left pe-4">
                    {amount}
                </DataGridTableFootRowCell>
            </DataGridTableFootRow>
        }
    };
    view! {
        <DataGrid
            table=table
            record_count=Signal::derive(deals)
            empty_message=|| "No deals match these filters"
            layout=DataGridLayout { dense: true, ..Default::default() }
        >
            <Card class="w-full gap-0 p-0">
                <CardHeader class="flex items-center justify-between gap-3 px-4 py-2">
                    <div class="flex min-w-0 flex-col gap-0.5">
                        <CardTitle class="truncate text-sm font-medium">"Pipeline"</CardTitle>
                        <CardDescription class="truncate text-xs tabular-nums">
                            {deals} " of " {DEALS.len()} " deals"
                        </CardDescription>
                    </div>
                    <CardAction class="flex shrink-0 items-center gap-2">
                        <Filters
                            variant=FiltersVariant::Advanced
                            advanced_align=Align::End
                            reorderable=true
                            fields=schema()
                            operator_labels=COMPACT_OPERATORS
                            // Le dernier nom suffit à distinguer deux lignes ; le chemin entier reste lu à voix haute.
                            path_collapse=CascaderCollapse::Start
                            max_path_segments=1
                            class="[--filter-field-width:9rem] [--filter-operator-width:6.5rem] [--filter-value-width:10.5rem]"
                            query=query
                            on_query_change=move |change: FilterChange| apply(change.query)
                        />
                        <Button
                            variant=ButtonVariant::Ghost
                            disabled=Signal::derive(move || query.with(|query| *query == seed()))
                            on:click=move |_| apply(seed())
                        >
                            "Reset"
                        </Button>
                    </CardAction>
                </CardHeader>
                <CardContent class="border-y px-0">
                    <DataGridScrollArea>
                        <DataGridTable footer_content=footer />
                    </DataGridScrollArea>
                </CardContent>
                // `border-t-0` : deux styles dessinent déjà ce trait.
                <CardFooter class="border-t-0 px-4 py-2.5">
                    <DataGridPagination
                        sizes=vec![5, 10, 25]
                        class="flex-row py-0 *:py-0! **:order-none! *:last:flex-row!"
                    />
                </CardFooter>
            </Card>
        </DataGrid>
    }
}
