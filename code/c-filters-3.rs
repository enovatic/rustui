use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

/// Une valeur, la couleur de sa pastille et celle de son badge.
struct Tone {
    value: &'static str,
    label: &'static str,
    dot: &'static str,
    badge: &'static str,
}

static STATUSES: [Tone; 6] = [
    Tone {
        value: "backlog",
        label: "Backlog",
        dot: "bg-zinc-400",
        badge: "border-zinc-500/20 bg-zinc-500/10 text-zinc-700 dark:border-zinc-400/25 dark:bg-zinc-400/15 dark:text-zinc-300",
    },
    Tone {
        value: "in-progress",
        label: "In progress",
        dot: "bg-amber-500",
        badge: "border-amber-500/20 bg-amber-500/10 text-amber-700 dark:border-amber-400/25 dark:bg-amber-400/15 dark:text-amber-300",
    },
    Tone {
        value: "review",
        label: "In review",
        dot: "bg-sky-500",
        badge: "border-sky-500/20 bg-sky-500/10 text-sky-700 dark:border-sky-400/25 dark:bg-sky-400/15 dark:text-sky-300",
    },
    Tone {
        value: "done",
        label: "Done",
        dot: "bg-emerald-500",
        badge: "border-emerald-500/20 bg-emerald-500/10 text-emerald-700 dark:border-emerald-400/25 dark:bg-emerald-400/15 dark:text-emerald-300",
    },
    Tone {
        value: "shipped",
        label: "Shipped",
        dot: "bg-violet-500",
        badge: "border-violet-500/20 bg-violet-500/10 text-violet-700 dark:border-violet-400/25 dark:bg-violet-400/15 dark:text-violet-300",
    },
    Tone {
        value: "cancelled",
        label: "Cancelled",
        dot: "bg-rose-500",
        badge: "border-rose-500/20 bg-rose-500/10 text-rose-700 dark:border-rose-400/25 dark:bg-rose-400/15 dark:text-rose-300",
    },
];

static PRIORITIES: [Tone; 5] = [
    Tone {
        value: "low",
        label: "Low",
        dot: "bg-emerald-500",
        badge: "border-emerald-500/20 bg-emerald-500/10 text-emerald-700 dark:border-emerald-400/25 dark:bg-emerald-400/15 dark:text-emerald-300",
    },
    Tone {
        value: "medium",
        label: "Medium",
        dot: "bg-yellow-500",
        badge: "border-yellow-500/20 bg-yellow-500/10 text-yellow-700 dark:border-yellow-400/25 dark:bg-yellow-400/15 dark:text-yellow-300",
    },
    Tone {
        value: "high",
        label: "High",
        dot: "bg-violet-500",
        badge: "border-violet-500/20 bg-violet-500/10 text-violet-700 dark:border-violet-400/25 dark:bg-violet-400/15 dark:text-violet-300",
    },
    Tone {
        value: "urgent",
        label: "Urgent",
        dot: "bg-orange-500",
        badge: "border-orange-500/20 bg-orange-500/10 text-orange-700 dark:border-orange-400/25 dark:bg-orange-400/15 dark:text-orange-300",
    },
    Tone {
        value: "critical",
        label: "Critical",
        dot: "bg-rose-500",
        badge: "border-rose-500/20 bg-rose-500/10 text-rose-700 dark:border-rose-400/25 dark:bg-rose-400/15 dark:text-rose-300",
    },
];

/// Une ligne du menu : le mot est déjà écrit, une pastille suffit pour la couleur.
fn to_option(tone: &Tone) -> FilterOption {
    let dot = tone.dot;
    FilterOption::new(tone.value, tone.label)
        .icon(move || view! { <span class=cn!("size-2.5 shrink-0 rounded-full", dot) /> })
}

fn tone(option: &FilterOption) -> Option<&'static Tone> {
    STATUSES.iter().chain(&PRIORITIES).find(|tone| tone.value == option.value)
}

/// Au-delà, les badges cèdent la place à une pile dont la largeur ne change plus.
const BADGE_LIMIT: usize = 2;

fn badges_or_stack(options: &[FilterOption], fallback: &'static str) -> AnyView {
    if options.is_empty() {
        return fallback.into_any();
    }
    if options.len() > BADGE_LIMIT {
        return stacked_dots(options);
    }
    let badges = options
        .iter()
        .map(|option| {
            let class = cn!("px-2 py-0.5", tone(option).map_or("", |tone| tone.badge));
            let label = option.label.clone();
            view! {
                <Badge variant=BadgeVariant::Outline class=class>
                    {label}
                </Badge>
            }
        })
        .collect_view();
    view! { <span class="flex items-center gap-2">{badges}</span> }.into_any()
}

/// Quatre pastilles au plus ; le nombre, lui, est toujours le vrai.
fn stacked_dots(options: &[FilterOption]) -> AnyView {
    let dots = options
        .iter()
        .take(4)
        .map(|option| {
            let dot = tone(option).map_or("bg-muted-foreground", |tone| tone.dot);
            view! { <span class=cn!("ring-background -ml-1 size-2.5 rounded-full ring-2 first:ml-0", dot) /> }
        })
        .collect_view();
    view! {
        <span class="flex items-center gap-1.5">
            <span class="flex items-center">{dots}</span>
            <span class="text-muted-foreground text-xs tabular-nums">{options.len()}</span>
        </span>
    }
    .into_any()
}

fn schema() -> Vec<FilterField> {
    vec![
        // `is_any_of` attend plusieurs valeurs : c'est l'opérateur qui ouvre un menu à choix multiple.
        FilterField::new("status", "Status")
            .value_type(FilterValueType::Select)
            .default_operator("is_any_of")
            .options(STATUSES.iter().map(to_option))
            .searchable(false)
            .render_value(|display| badges_or_stack(&display.options, "any status"))
            .icon(|| view! { <Icon icon=lucide::CIRCLE_DOT_ICON /> }),
        FilterField::new("priority", "Priority")
            .value_type(FilterValueType::Multiselect)
            .options(PRIORITIES.iter().map(to_option))
            .searchable(false)
            .render_value(|display| badges_or_stack(&display.options, "any priority"))
            .icon(|| view! { <Icon icon=lucide::FLAG_ICON /> }),
        FilterField::new("title", "Title").icon(|| view! { <Icon icon=lucide::TYPE_ICON /> }),
    ]
}

#[component]
pub fn CFilters3() -> impl IntoView {
    let query = RwSignal::new(FilterQuery::new([
        FilterRule::new("seed-1", ["status"], "is_any_of").value(vec![
            "backlog",
            "in-progress",
            "review",
            "done",
            "shipped",
        ]),
        FilterRule::new("seed-2", ["priority"], "has_any_of").value(vec!["urgent", "critical"]),
        // « n'est pas vide » ne prend pas de valeur : la puce s'arrête à la condition.
        FilterRule::new("seed-3", ["title"], "not_empty"),
    ]));
    view! {
        <Filters
            fields=schema()
            query=query
            on_query_change=move |change: FilterChange| query.set(change.query)
            show_clear=true
        />
    }
}
