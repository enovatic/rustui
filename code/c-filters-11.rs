use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

/// Valeur, libellé et couleur d'une option.
type Tones = &'static [(&'static str, &'static str, &'static str)];

const STATUSES: Tones = &[
    ("todo", "To do", "bg-zinc-400"),
    ("in-progress", "In progress", "bg-amber-500"),
    ("blocked", "Blocked", "bg-destructive"),
    ("done", "Done", "bg-emerald-500"),
];

/// Du froid au chaud : l'ordre se lit sans les mots.
const PRIORITIES: Tones = &[
    ("low", "Low", "bg-emerald-500"),
    ("medium", "Medium", "bg-yellow-500"),
    ("high", "High", "bg-orange-500"),
    ("urgent", "Urgent", "bg-rose-500"),
];

const TEAM: [(&str, &str, &str); 6] = [
    ("ada", "Ada Lovelace", "women/1"),
    ("grace", "Grace Hopper", "women/2"),
    ("alan", "Alan Turing", "men/3"),
    ("katherine", "Katherine Johnson", "women/4"),
    ("edsger", "Edsger Dijkstra", "men/5"),
    ("barbara", "Barbara Liskov", "women/6"),
];

const LABELS: [(&str, &str); 4] =
    [("bug", "Bug"), ("feature", "Feature"), ("chore", "Chore"), ("regression", "Regression")];

#[component]
fn Dot(class: &'static str) -> impl IntoView {
    view! { <span class=cn!("size-2 shrink-0 rounded-full", class) /> }
}

#[component]
fn Person(img: &'static str, name: &'static str) -> impl IntoView {
    let initials = name.split(' ').filter_map(|part| part.chars().next()).collect::<String>();
    view! {
        <Avatar class="size-5">
            <AvatarImage src=format!("https://randomuser.me/api/portraits/{img}.jpg") alt=name />
            <AvatarFallback class="text-[10px]">{initials.clone()}</AvatarFallback>
        </Avatar>
    }
}

/// Une pastille et son nom, ou les pastilles empilées et leur nombre.
fn stacked_dots(options: &[FilterOption], tones: Tones, empty: &'static str) -> AnyView {
    let tone = |option: &FilterOption| {
        tones.iter().find(|(value, _, _)| *value == option.value).map_or("bg-muted-foreground", |(_, _, tone)| tone)
    };
    match options {
        [] => empty.into_any(),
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

/// Les trois premiers visages, puis le nom s'il n'y en a qu'un, ou leur nombre.
fn stacked_people(options: &[FilterOption]) -> AnyView {
    if options.is_empty() {
        return "anyone".into_any();
    }
    let faces = options
        .iter()
        .take(3)
        .filter_map(|option| TEAM.into_iter().find(|(value, _, _)| *value == option.value))
        .map(|(_, name, img)| view! { <Person img=img name=name /> })
        .collect_view();
    let summary = match options {
        [only] => view! { <span class="truncate">{only.label.clone()}</span> }.into_any(),
        many => view! { <span class="text-muted-foreground text-xs tabular-nums">{many.len()}</span> }.into_any(),
    };
    view! {
        <span class="flex min-w-0 items-center gap-1.5">
            <AvatarGroup>{faces}</AvatarGroup>
            {summary}
        </span>
    }
    .into_any()
}

/// `column` est le nom du champ dans la base : le composant ne le lit pas, mais `describe` s'en sert.
fn schema() -> Vec<FilterField> {
    let dots = |tones: Tones| {
        tones
            .iter()
            .map(|&(value, label, tone)| FilterOption::new(value, label).icon(move || view! { <Dot class=tone /> }))
    };
    vec![
        FilterField::new("title", "Title").column("subject").icon(|| view! { <Icon icon=lucide::TYPE_ICON /> }),
        FilterField::new("status", "Status")
            .value_type(FilterValueType::Select)
            .default_operator("is_any_of")
            .options(dots(STATUSES))
            .column("state")
            .render_value(|display| stacked_dots(&display.options, STATUSES, "any status"))
            .searchable(false)
            .icon(|| view! { <Icon icon=lucide::CIRCLE_DOT_ICON /> }),
        FilterField::new("labels", "Labels")
            .value_type(FilterValueType::Multiselect)
            .options(LABELS.map(|(value, label)| FilterOption::new(value, label)))
            .column("label_slugs")
            .icon(|| view! { <Icon icon=lucide::TAGS_ICON /> }),
        FilterField::new("priority", "Priority")
            .value_type(FilterValueType::Select)
            .default_operator("is_any_of")
            .searchable(false)
            .options(dots(PRIORITIES))
            .column("priority")
            .render_value(|display| stacked_dots(&display.options, PRIORITIES, "any priority"))
            .icon(|| view! { <Icon icon=lucide::SIGNAL_ICON /> }),
        FilterField::new("assignee", "Assignee")
            .value_type(FilterValueType::Multiselect)
            .placeholder("Search people...")
            .class("w-56")
            .options(TEAM.map(|(value, name, img)| {
                FilterOption::new(value, name).icon(move || view! { <Person img=img name=name /> })
            }))
            .column("assignee_ids")
            .pin_selected(true)
            .sort_selected(FilterSortSelected::Label)
            .render_value(|display| stacked_people(&display.options))
            .icon(|| view! { <Icon icon=lucide::USER_ROUND_CHECK_ICON /> }),
        FilterField::new("estimate", "Estimate")
            .value_type(FilterValueType::Number)
            .default_operator("lte")
            .column("story_points")
            .icon(|| view! { <Icon icon=lucide::HASH_ICON /> }),
        // Une branche n'a pas de colonne : ce sont ses feuilles qui en ont une.
        FilterField::new("repo", "Repository").icon(|| view! { <Icon icon=lucide::FOLDER_GIT2_ICON /> }).fields([
            FilterField::new("name", "Name").column("repository_name"),
            FilterField::new("branch", "Branch").column("repository_branch"),
            FilterField::new("stars", "Stars").value_type(FilterValueType::Number).column("repository_stars"),
        ]),
    ]
}

/// Une requête que des puces ne peuvent pas écrire : le terme du milieu est un groupe « ou ».
fn seed() -> FilterQuery {
    FilterQuery::new([
        FilterNode::from(FilterRule::new("seed-1", ["status"], "is_any_of").value(["in-progress", "blocked"])),
        FilterNode::from(FilterGroup::nested(
            "seed-group",
            FilterCombinator::Or,
            [
                FilterRule::new("seed-2", ["estimate"], "between").value([3, 8]),
                FilterRule::new("seed-3", ["title"], "contains").value("migration"),
            ],
        )),
        FilterNode::from(FilterRule::new("seed-4", ["repo", "stars"], "gte").value(100)),
    ])
}

/// Deux niveaux : un « et » dans un « ou ».
fn deep() -> FilterQuery {
    let inner = FilterGroup::nested(
        "deep-inner",
        FilterCombinator::And,
        [
            FilterRule::new("deep-3", ["estimate"], "gte").value(8),
            FilterRule::new("deep-4", ["repo", "branch"], "starts_with").value("release/"),
        ],
    );
    let outer = FilterGroup::nested(
        "deep-outer",
        FilterCombinator::Or,
        [FilterNode::from(FilterRule::new("deep-2", ["status"], "is").value("blocked")), FilterNode::from(inner)],
    );
    FilterQuery::new([
        FilterNode::from(FilterRule::new("deep-1", ["labels"], "has_any_of").value(["bug", "regression"])),
        FilterNode::from(outer),
    ])
}

fn operator_text(operator: &str) -> &str {
    match operator {
        "not_contains" => "does not contain",
        "starts_with" => "starts with",
        "ends_with" => "ends with",
        "is_not" => "is not",
        "empty" => "is empty",
        "not_empty" => "is not empty",
        "eq" => "=",
        "neq" => "!=",
        "gt" => ">",
        "gte" => ">=",
        "lt" => "<",
        "lte" => "<=",
        "not_between" => "not between",
        "is_any_of" => "is any of",
        "is_none_of" => "is none of",
        "has_any_of" => "has any of",
        "has_all_of" => "has all of",
        "has_none_of" => "has none of",
        other => other,
    }
}

/// Nom de colonne du champ visé. Un champ disparu du schéma garde son chemin.
fn column_of(fields: &[FilterField], path: &[String]) -> String {
    let mut ids = path.iter();
    let root = ids.next().and_then(|id| fields.iter().find(|field| field.id == *id));
    let leaf = ids.try_fold(root, |field, id| Some(field?.fields.iter().find(|child| child.id == *id).map(|f| &**f)));
    leaf.flatten().and_then(|field| field.column.clone()).unwrap_or_else(|| path.join("."))
}

fn describe_value(value: &FilterValue) -> String {
    match value {
        FilterValue::Number(_) | FilterValue::Bool(_) => value.to_string(),
        _ => format!("'{value}'"),
    }
}

fn describe_rule(fields: &[FilterField], rule: &FilterRule) -> String {
    let column = column_of(fields, &rule.path);
    // Une règle existe dès que son champ est choisi, avant sa condition.
    if !rule.is_complete() {
        return format!("{column} ...");
    }
    let word = operator_text(&rule.operator);
    let values = rule.value.to_values().iter().map(describe_value).collect::<Vec<_>>();
    let text = match (rule.operator.as_str(), values.as_slice()) {
        (_, []) => format!("{column} {word}"),
        ("between" | "not_between", [from, to]) => format!("{column} {word} {from} and {to}"),
        (_, [only]) => format!("{column} {word} {only}"),
        _ => format!("{column} {word} ({})", values.join(", ")),
    };
    if rule.negated { format!("NOT ({text})") } else { text }
}

/// La requête en une ligne. Chaque groupe garde ses parenthèses : on voit où s'arrête le « ou ».
fn describe(fields: &[FilterField], group: &FilterGroup) -> String {
    let terms = group.rules.iter().map(|node| match node {
        FilterNode::Rule(rule) => describe_rule(fields, rule),
        FilterNode::Group(group) => match describe(fields, group) {
            inner if inner.is_empty() => inner,
            inner => format!("({inner})"),
        },
    });
    let joiner = match group.combinator {
        FilterCombinator::And => " AND ",
        FilterCombinator::Or => " OR ",
    };
    terms.filter(|term| !term.is_empty()).collect::<Vec<_>>().join(joiner)
}

#[component]
pub fn CFilters11() -> impl IntoView {
    let fields = StoredValue::new(schema());
    let query = RwSignal::new(seed());
    let expression = move || {
        let text = fields.with_value(|fields| query.with(|query| describe(fields, query)));
        if text.is_empty() { "everything".to_string() } else { text }
    };
    view! {
        <div class="flex w-full flex-col gap-4">
            <Card class="w-full">
                <CardContent>
                    <Filters
                        variant=FiltersVariant::Advanced
                        advanced_mode=FiltersAdvancedMode::Inline
                        reorderable=true
                        fields=fields.get_value()
                        query=query
                        on_query_change=move |change: FilterChange| query.set(change.query)
                    />
                </CardContent>
            </Card>
            <div class="flex min-w-0 flex-col gap-2">
                <div class="flex flex-wrap items-center gap-2">
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on:click=move |_| query.set(deep())>
                        "Nest two levels"
                    </Button>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm on:click=move |_| query.set(seed())>
                        "Reset"
                    </Button>
                    <span class="text-muted-foreground ms-auto text-sm tabular-nums">
                        {move || query.with(FilterQuery::count_rules)} " rules"
                    </span>
                </div>
                <code class="bg-muted dark:bg-muted/60 block w-full overflow-x-auto rounded-md border p-3 text-xs">
                    {expression}
                </code>
            </div>
        </div>
    }
}
