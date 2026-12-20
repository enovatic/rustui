use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[derive(Clone, Copy, PartialEq)]
enum Locale {
    En,
    De,
    Ja,
}

/// Le même texte en anglais, en allemand et en japonais.
type Words = [&'static str; 3];

impl Locale {
    fn pick(self, words: Words) -> &'static str {
        words[self as usize]
    }

    /// Textes du composant. Ce qui n'est pas traduit ici n'apparaît jamais dans cette barre.
    fn labels(self) -> FilterLabels {
        match self {
            Self::En => DEFAULT_FILTER_LABELS,
            Self::De => FilterLabels {
                add_filter: "Filter hinzufügen",
                search_fields: "Attribute suchen...",
                search_operators: "Bedingungen suchen...",
                search_options: "Optionen suchen...",
                fields_label: "Attribute",
                filters_label: "Filter",
                chip_menu: |field| format!("Optionen für {field}"),
                clear: "Zurücksetzen",
                apply: "Übernehmen",
                discard: "Verwerfen",
                remove: "Entfernen",
                duplicate: "Duplizieren",
                negate: "Umkehren",
                // L'allemand place « nicht » après le verbe : aucun préfixe ne convient.
                negated: |operator| match operator {
                    "beginnt mit" => "beginnt nicht mit".into(),
                    "endet mit" => "endet nicht mit".into(),
                    "enthält alle von" => "enthält nicht alle von".into(),
                    other => other.into(),
                },
                empty: "Keine Ergebnisse",
                value_placeholder: "Text eingeben...",
                no_value: "kein Wert",
                incomplete: "unvollständiger Filter",
                select_condition: "Bedingung wählen",
                read_only: "Schreibgeschützt. Diese Filter können nicht geändert werden.",
                value_count: |count| format!("{count} ausgewählt"),
                value_detail: |summary, values| format!("{summary}: {}", values.join(", ")),
                value_range: |from, to| format!("{from} bis {to}"),
                range_from: |field| format!("{field} von"),
                range_to: |field| format!("{field} bis"),
                range_separator: "bis",
                count_announcement: |count| format!("{count} Filter aktiv"),
                results_announcement: |count| {
                    if count == 1 { "1 Ergebnis".into() } else { format!("{count} Ergebnisse") }
                },
                ..DEFAULT_FILTER_LABELS
            },
            Self::Ja => FilterLabels {
                add_filter: "フィルターを追加",
                search_fields: "属性を検索...",
                search_operators: "条件を検索...",
                search_options: "オプションを検索...",
                fields_label: "属性",
                filters_label: "フィルター",
                chip_menu: |field| format!("{field}のフィルターオプション"),
                clear: "クリア",
                apply: "適用",
                discard: "破棄",
                remove: "削除",
                duplicate: "複製",
                negate: "反転",
                // En japonais, c'est le verbe qui porte la négation.
                negated: |operator| match operator {
                    "で始まる" => "で始まらない".into(),
                    "で終わる" => "で終わらない".into(),
                    "のすべてを含む" => "のすべては含まない".into(),
                    other => other.into(),
                },
                empty: "結果がありません",
                value_placeholder: "テキストを入力...",
                no_value: "値なし",
                incomplete: "不完全なフィルター",
                select_condition: "条件を選択",
                read_only: "読み取り専用です。これらのフィルターは変更できません。",
                value_count: |count| format!("{count}件選択"),
                value_detail: |summary, values| format!("{summary}: {}", values.join("、")),
                value_range: |from, to| format!("{from}から{to}"),
                range_from: |field| format!("{field}（開始）"),
                range_to: |field| format!("{field}（終了）"),
                range_separator: "から",
                count_announcement: |count| format!("フィルター{count}件を適用中"),
                results_announcement: |count| format!("{count}件の結果"),
                ..DEFAULT_FILTER_LABELS
            },
        }
    }

    /// Les conditions ont leur propre table : on peut les reformuler sans toucher au reste.
    fn operators(self) -> FilterOperatorLabels {
        match self {
            Self::En => &[],
            Self::De => &[
                ("contains", "enthält"),
                ("not_contains", "enthält nicht"),
                ("starts_with", "beginnt mit"),
                ("ends_with", "endet mit"),
                ("is", "ist"),
                ("is_not", "ist nicht"),
                ("is_any_of", "ist eines von"),
                ("is_none_of", "ist keines von"),
                ("has_any_of", "enthält eines von"),
                ("has_all_of", "enthält alle von"),
                ("has_none_of", "enthält keines von"),
                ("eq", "ist gleich"),
                ("neq", "ist ungleich"),
                ("gt", "ist größer als"),
                ("gte", "ist mindestens"),
                ("lt", "ist kleiner als"),
                ("lte", "ist höchstens"),
                ("between", "liegt zwischen"),
                ("not_between", "liegt nicht zwischen"),
                ("empty", "ist leer"),
                ("not_empty", "ist nicht leer"),
            ],
            Self::Ja => &[
                ("contains", "を含む"),
                ("not_contains", "を含まない"),
                ("starts_with", "で始まる"),
                ("ends_with", "で終わる"),
                ("is", "と等しい"),
                ("is_not", "と等しくない"),
                ("is_any_of", "のいずれか"),
                ("is_none_of", "のいずれでもない"),
                ("has_any_of", "のいずれかを含む"),
                ("has_all_of", "のすべてを含む"),
                ("has_none_of", "のいずれも含まない"),
                ("eq", "と等しい"),
                ("neq", "と等しくない"),
                ("gt", "より大きい"),
                ("gte", "以上"),
                ("lt", "より小さい"),
                ("lte", "以下"),
                ("between", "の範囲内"),
                ("not_between", "の範囲外"),
                ("empty", "が空"),
                ("not_empty", "が空でない"),
            ],
        }
    }

    fn changes(self, count: usize) -> String {
        match self {
            Self::En if count == 1 => "1 change".into(),
            Self::En => format!("{count} changes"),
            Self::De if count == 1 => "1 Änderung".into(),
            Self::De => format!("{count} Änderungen"),
            Self::Ja => format!("変更{count}件"),
        }
    }
}

const FIELDS: [(&str, Words); 5] = [
    ("title", ["Title", "Titel", "タイトル"]),
    ("status", ["Status", "Status", "ステータス"]),
    ("priority", ["Priority", "Priorität", "優先度"]),
    ("assignee", ["Assignee", "Bearbeiter", "担当者"]),
    ("score", ["Score", "Punktzahl", "スコア"]),
];

const STATUSES: [(&str, &str, Words); 5] = [
    ("todo", "bg-zinc-400", ["To Do", "Offen", "未着手"]),
    ("in-progress", "bg-amber-500", ["In Progress", "In Bearbeitung", "進行中"]),
    ("review", "bg-sky-500", ["In Review", "In Prüfung", "レビュー中"]),
    ("done", "bg-emerald-500", ["Done", "Erledigt", "完了"]),
    ("cancelled", "bg-destructive", ["Cancelled", "Abgebrochen", "中止"]),
];

const PRIORITIES: [(&str, &str, Words); 5] = [
    ("low", "bg-emerald-500", ["Low", "Niedrig", "低"]),
    ("medium", "bg-yellow-500", ["Medium", "Mittel", "中"]),
    ("high", "bg-violet-500", ["High", "Hoch", "高"]),
    ("urgent", "bg-orange-500", ["Urgent", "Dringend", "緊急"]),
    ("critical", "bg-destructive", ["Critical", "Kritisch", "重大"]),
];

const ANY_STATUS: Words = ["any status", "beliebiger Status", "すべてのステータス"];
const ANY_PRIORITY: Words = ["any priority", "beliebige Priorität", "すべての優先度"];
const ANYONE: Words = ["anyone", "alle", "全員"];

const TEAM: [(&str, &str, &str); 8] = [
    ("ada", "Ada Lovelace", "women/1"),
    ("grace", "Grace Hopper", "women/2"),
    ("alan", "Alan Turing", "men/3"),
    ("katherine", "Katherine Johnson", "women/4"),
    ("edsger", "Edsger Dijkstra", "men/5"),
    ("barbara", "Barbara Liskov", "women/6"),
    ("tim", "Tim Berners-Lee", "men/7"),
    ("margaret", "Margaret Hamilton", "women/8"),
];

fn field_label(locale: Locale, id: &str) -> &'static str {
    let (_, words) = FIELDS.into_iter().find(|(field, _)| *field == id).expect("champ inconnu");
    locale.pick(words)
}

/// La couleur suit la valeur, jamais la langue.
fn tone(option: &FilterOption) -> &'static str {
    let mut tones = STATUSES.into_iter().chain(PRIORITIES);
    tones.find(|(value, _, _)| *value == option.value).map_or("bg-muted-foreground", |(_, tone, _)| tone)
}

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

/// Pastilles qui se chevauchent, et leur nombre.
fn stacked_dots(options: &[FilterOption], empty: &'static str) -> AnyView {
    match options {
        [] => empty.into_any(),
        [only] => view! {
            <span class="flex items-center gap-1.5">
                <Dot class=tone(only) />
                {only.label.clone()}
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

fn face(option: &FilterOption) -> AnyView {
    let person = TEAM.into_iter().find(|(value, _, _)| *value == option.value);
    person.map(|(_, name, img)| view! { <Person img=img name=name /> }).into_any()
}

/// Trois visages au plus, puis le nombre de ceux qui restent.
fn stacked_people(options: &[FilterOption], empty: &'static str) -> AnyView {
    match options {
        [] => empty.into_any(),
        [only] => view! {
            <span class="flex items-center gap-1.5">
                {face(only)}
                {only.label.clone()}
            </span>
        }
        .into_any(),
        many => {
            let faces = many.iter().take(3).map(face).collect_view();
            let overflow = many.len().saturating_sub(3);
            let overflow = (overflow > 0).then(|| {
                view! { <span class="text-muted-foreground text-xs tabular-nums">"+" {overflow}</span> }
            });
            view! {
                <span class="flex items-center gap-1.5">
                    <AvatarGroup class="-space-x-1 *:data-[slot=avatar]:size-4">
                        {faces}
                    </AvatarGroup>
                    {overflow}
                </span>
            }
            .into_any()
        }
    }
}

fn schema(locale: Locale) -> Vec<FilterField> {
    let field = |id| FilterField::new(id, field_label(locale, id));
    let option = |(value, tone, words): (&str, &'static str, Words)| {
        FilterOption::new(value, locale.pick(words)).icon(move || view! { <Dot class=tone /> })
    };
    vec![
        field("title").icon(|| view! { <Icon icon=lucide::TYPE_ICON /> }),
        field("status")
            .value_type(FilterValueType::Select)
            .default_operator("is_any_of")
            .options(STATUSES.map(option))
            .searchable(false)
            .render_value(move |display| stacked_dots(&display.options, locale.pick(ANY_STATUS)))
            .icon(|| view! { <Icon icon=lucide::CIRCLE_DOT_ICON /> }),
        field("priority")
            .value_type(FilterValueType::Multiselect)
            .options(PRIORITIES.map(option))
            .searchable(false)
            .render_value(move |display| stacked_dots(&display.options, locale.pick(ANY_PRIORITY)))
            .icon(|| view! { <Icon icon=lucide::FLAG_ICON /> }),
        field("assignee")
            .value_type(FilterValueType::Multiselect)
            .class("w-56")
            .options(TEAM.map(|(value, name, img)| {
                FilterOption::new(value, name).icon(move || view! { <Person img=img name=name /> })
            }))
            .sort_selected(FilterSortSelected::Label)
            .render_value(move |display| stacked_people(&display.options, locale.pick(ANYONE)))
            .icon(|| view! { <Icon icon=lucide::USER_ROUND_CHECK_ICON /> }),
        field("score").value_type(FilterValueType::Number).icon(|| view! { <Icon icon=lucide::HASH_ICON /> }),
    ]
}

/// Un réglage et toutes ses valeurs. Rappuyer sur la valeur choisie ne la retire pas.
#[component]
fn Setting<T: Copy + PartialEq + Send + Sync + 'static, const N: usize>(
    id: &'static str,
    label: &'static str,
    value: RwSignal<T>,
    options: [(T, &'static str); N],
) -> impl IntoView {
    let pressed = Signal::derive(move || {
        let current = value.get();
        options.iter().filter(|(option, _)| *option == current).map(|(_, label)| label.to_string()).collect::<Vec<_>>()
    });
    let press = move |next: Vec<String>| {
        if let Some((option, _)) = options.iter().find(|(_, label)| next.iter().any(|next| next == label)) {
            value.set(*option);
        }
    };
    view! {
        <div class="flex shrink-0 flex-col gap-1.5">
            <span id=id class="text-muted-foreground text-xs font-medium">
                {label}
            </span>
            <ToggleGroup
                attr:aria-labelledby=id
                variant=ToggleVariant::Outline
                size=ToggleSize::Sm
                spacing=0.0
                value=pressed
                on_value_change=press
            >
                {options
                    .into_iter()
                    .map(|(_, label)| view! { <ToggleGroupItem value=label>{label}</ToggleGroupItem> })
                    .collect_view()}
            </ToggleGroup>
        </div>
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Interaction {
    Editable,
    ReadOnly,
    Disabled,
}

#[derive(Clone, PartialEq)]
struct Change {
    reason: FilterChangeReason,
    field: Option<String>,
    count: usize,
}

/// Les trois derniers changements. Un changement répété augmente le compte du plus récent.
fn record(changes: &mut Vec<Change>, change: &FilterChange) {
    let (reason, field) = (change.reason, change.field.as_ref().map(|field| field.id.clone()));
    match changes.first_mut() {
        Some(newest) if newest.reason == reason && newest.field == field => newest.count += 1,
        _ => changes.insert(0, Change { reason, field, count: 1 }),
    }
    changes.truncate(3);
}

#[component]
pub fn CFilters12() -> impl IntoView {
    let locale = RwSignal::new(Locale::En);
    let size = RwSignal::new(FilterSize::Default);
    let interaction = RwSignal::new(Interaction::Editable);
    let fires = RwSignal::new(0);
    let changes = RwSignal::new(Vec::<Change>::new());
    let query = RwSignal::new(FilterQuery::new([
        FilterRule::new("seed-1", ["status"], "is_any_of").value(vec!["in-progress", "review"]),
        FilterRule::new("seed-2", ["priority"], "has_any_of").value(vec!["urgent"]),
        FilterRule::new("seed-3", ["assignee"], "has_any_of").value(vec!["ada", "grace", "alan", "katherine"]),
        FilterRule::new("seed-4", ["score"], "gte").value(60),
    ]));
    let on_query_change = move |change: FilterChange| {
        changes.update(|changes| record(changes, &change));
        fires.update(|fires| *fires += 1);
        query.set(change.query);
    };
    let badges = move || {
        let locale = locale.get();
        let badge = |(at, Change { reason, field, count }): (usize, Change)| {
            let variant = if at == 0 { BadgeVariant::Default } else { BadgeVariant::Secondary };
            let field = field.map(|id| view! { <span class="opacity-75">{field_label(locale, &id)}</span> });
            let count = (count > 1).then(|| view! { <span class="tabular-nums opacity-75">"×" {count}</span> });
            view! {
                <Badge variant=variant class="gap-1.5">
                    <span class="font-mono">{reason.as_str()}</span>
                    {field}
                    {count}
                </Badge>
            }
        };
        changes.get().into_iter().enumerate().map(badge).collect_view()
    };
    view! {
        <div class="flex w-full flex-col gap-2.5 min-[30rem]:gap-4">
            <Filters
                fields=Signal::derive(move || schema(locale.get()))
                query=query
                size=size
                read_only=Signal::derive(move || interaction.get() == Interaction::ReadOnly)
                disabled=Signal::derive(move || interaction.get() == Interaction::Disabled)
                labels=Signal::derive(move || locale.get().labels())
                operator_labels=Signal::derive(move || locale.get().operators())
                show_clear=true
                class=Signal::derive(move || {
                    cn!(
                        "-mx-1.5 rounded-md p-1.5 transition-colors",
                        "data-readonly:bg-muted data-readonly:inset-ring-border data-readonly:inset-ring",
                        if interaction.get() == Interaction::Disabled { "opacity-60" } else { "" },
                    )
                })
                on_query_change=on_query_change
            />
            <div class="w-full">
                <div class="flex flex-wrap items-end gap-x-6 gap-y-3 pb-3">
                    <Setting
                        id="c-filters-12-language"
                        label="Language"
                        value=locale
                        options=[(Locale::En, "English"), (Locale::De, "Deutsch"), (Locale::Ja, "日本語")]
                    />
                    <Setting
                        id="c-filters-12-size"
                        label="Size"
                        value=size
                        options=[(FilterSize::Sm, "Small"), (FilterSize::Default, "Default")]
                    />
                    <Setting
                        id="c-filters-12-state"
                        label="State"
                        value=interaction
                        options=[
                            (Interaction::Editable, "Editable"),
                            (Interaction::ReadOnly, "Read only"),
                            (Interaction::Disabled, "Disabled"),
                        ]
                    />
                </div>
                <div class="border-border/60 flex flex-wrap items-center gap-1.5 border-t py-2">
                    <span class="text-muted-foreground text-xs tabular-nums">
                        {move || locale.get().changes(fires.get())}
                    </span>
                    {badges}
                </div>
            </div>
        </div>
    }
}
