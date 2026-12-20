use futures::channel::oneshot;
use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;
use std::time::Duration;

const STATUSES: [(&str, &str, &str); 5] = [
    ("todo", "To Do", "bg-zinc-400"),
    ("in-progress", "In Progress", "bg-amber-500"),
    ("review", "In Review", "bg-sky-500"),
    ("done", "Done", "bg-emerald-500"),
    ("cancelled", "Cancelled", "bg-destructive"),
];

const PRIORITIES: [(&str, &str, &str); 4] = [
    ("low", "Low", "text-emerald-500!"),
    ("medium", "Medium", "text-yellow-500!"),
    ("high", "High", "text-orange-500!"),
    ("urgent", "Urgent", "text-rose-500!"),
];

const TEAM: [(&str, &str, &str); 20] = [
    ("ada", "Ada Lovelace", "women/1"),
    ("grace", "Grace Hopper", "women/2"),
    ("alan", "Alan Turing", "men/3"),
    ("katherine", "Katherine Johnson", "women/4"),
    ("edsger", "Edsger Dijkstra", "men/5"),
    ("barbara", "Barbara Liskov", "women/6"),
    ("tim", "Tim Berners-Lee", "men/7"),
    ("margaret", "Margaret Hamilton", "women/8"),
    ("donald", "Donald Knuth", "men/9"),
    ("radia", "Radia Perlman", "women/10"),
    ("linus", "Linus Torvalds", "men/11"),
    ("anita", "Anita Borg", "women/12"),
    ("ken", "Ken Thompson", "men/13"),
    ("frances", "Frances Allen", "women/14"),
    ("dennis", "Dennis Ritchie", "men/15"),
    ("shafi", "Shafi Goldwasser", "women/16"),
    ("vint", "Vint Cerf", "men/17"),
    ("carol", "Carol Shaw", "women/18"),
    ("guido", "Guido van Rossum", "men/19"),
    ("jean", "Jean Bartik", "women/20"),
];

const COUNTRIES: &str = "Afghanistan,Albania,Algeria,Andorra,Angola,Argentina,Armenia,Australia,Austria,\
    Azerbaijan,Bahamas,Bahrain,Bangladesh,Barbados,Belarus,Belgium,Belize,Benin,Bhutan,Bolivia,Botswana,\
    Brazil,Brunei,Bulgaria,Burkina Faso,Burundi,Cambodia,Cameroon,Canada,Chad,Chile,China,Colombia,Comoros,\
    Congo,Costa Rica,Croatia,Cuba,Cyprus,Czechia,Denmark,Djibouti,Dominica,Ecuador,Egypt,Estonia,Eswatini,\
    Ethiopia,Fiji,Finland,France,Gabon,Gambia,Georgia,Germany,Ghana,Greece,Grenada,Guatemala,Guinea,Guyana,\
    Haiti,Honduras,Hungary,Iceland,India,Indonesia,Iran,Iraq,Ireland,Israel,Italy,Jamaica,Japan,Jordan,\
    Kazakhstan,Kenya,Kuwait,Kyrgyzstan,Laos,Latvia,Lebanon,Lesotho,Liberia,Libya,Lithuania,Luxembourg,\
    Madagascar,Malawi,Malaysia,Maldives,Mali,Malta,Mexico,Moldova,Monaco,Mongolia,Morocco,Mozambique,Namibia,\
    Nepal,Netherlands,New Zealand,Nicaragua,Nigeria,Norway,Oman,Pakistan,Panama,Paraguay,Peru,Philippines,\
    Poland,Portugal,Qatar,Romania,Rwanda,Senegal,Serbia,Singapore";

/// Annuaire trop long pour être envoyé d'un coup : il se charge par pages de 25.
async fn search_directory(query: String, cursor: Option<String>) -> Result<FilterLoadResult, String> {
    let (done, wait) = oneshot::channel();
    set_timeout(move || _ = done.send(()), Duration::from_millis(260));
    _ = wait.await;
    let needle = query.trim().to_lowercase();
    let matches = (1..=4000)
        .map(|index| FilterOption::new(format!("u-{}", index - 1), format!("Contact {index}")))
        .filter(|option| option.label.to_lowercase().contains(&needle))
        .collect::<Vec<_>>();
    let start = cursor.and_then(|cursor| cursor.parse().ok()).unwrap_or(0);
    let next = start + 25;
    let more = (next < matches.len()).then(|| next.to_string());
    let page = matches.into_iter().skip(start).take(25).collect::<Vec<_>>();
    Ok(FilterLoadResult::new(page).next_cursor(more))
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
fn Person(img: &'static str, name: &'static str) -> impl IntoView {
    let initials = name.split(' ').filter_map(|part| part.chars().next()).collect::<String>();
    view! {
        <Avatar class="size-5">
            <AvatarImage src=format!("https://randomuser.me/api/portraits/{img}.jpg") alt=name />
            <AvatarFallback class="text-[10px]">{initials.clone()}</AvatarFallback>
        </Avatar>
    }
}

#[component]
fn Unassigned() -> impl IntoView {
    view! {
        <Avatar class="size-5">
            <AvatarFallback class="text-muted-foreground [&_svg]:size-3">
                <Icon icon=lucide::USER_MINUS_ICON />
            </AvatarFallback>
        </Avatar>
    }
}

/// Classe de couleur d'une option, dans la table de son champ.
fn tone(table: &[(&str, &str, &'static str)], option: &FilterOption) -> Option<&'static str> {
    table.iter().find(|(value, _, _)| *value == option.value).map(|(_, _, tone)| *tone)
}

#[component]
fn Count(count: usize) -> impl IntoView {
    view! { <span class="text-muted-foreground text-xs tabular-nums">{count}</span> }
}

/// Pastilles qui se chevauchent, et leur nombre.
fn stacked_dots(options: &[FilterOption]) -> AnyView {
    match options {
        [] => "any status".into_any(),
        [only] => view! {
            <span class="flex items-center gap-1.5">
                <Dot class=tone(&STATUSES, only).unwrap_or("bg-muted-foreground") />
                {only.label.clone()}
            </span>
        }
        .into_any(),
        many => {
            let dots = many
                .iter()
                .take(4)
                .map(|option| {
                    let tone = tone(&STATUSES, option).unwrap_or("bg-muted-foreground");
                    view! { <span class=cn!("ring-background -ml-1 size-2.5 rounded-full ring-2 first:ml-0", tone) /> }
                })
                .collect_view();
            view! {
                <span class="flex items-center gap-1.5">
                    <span class="flex items-center">{dots}</span>
                    <Count count=many.len() />
                </span>
            }
            .into_any()
        }
    }
}

/// La même pile avec des étoiles : une priorité ne doit pas se lire comme un état.
fn stacked_stars(options: &[FilterOption]) -> AnyView {
    let color = |option| tone(&PRIORITIES, option).unwrap_or("text-muted-foreground");
    match options {
        [] => "any priority".into_any(),
        [only] => view! {
            <span class="flex items-center gap-1.5">
                <Star class=cn!("size-3.5", color(only)) />
                {only.label.clone()}
            </span>
        }
        .into_any(),
        many => {
            let stars = many
                .iter()
                .take(4)
                .map(|option| view! { <Star class=cn!("-ml-0.5 size-3.5 first:ml-0", color(option)) /> })
                .collect_view();
            view! {
                <span class="flex items-center gap-1.5">
                    <span class="flex items-center">{stars}</span>
                    <Count count=many.len() />
                </span>
            }
            .into_any()
        }
    }
}

/// Le visage d'un membre de l'équipe, ou l'icône de « personne ».
fn face(option: &FilterOption) -> AnyView {
    match TEAM.into_iter().find(|(value, _, _)| *value == option.value) {
        Some((_, name, img)) => view! { <Person img=img name=name /> }.into_any(),
        None => view! { <Unassigned /> }.into_any(),
    }
}

/// Trois visages au plus, puis le nombre de ceux qui restent.
fn stacked_people(options: &[FilterOption]) -> AnyView {
    match options {
        [] => "anyone".into_any(),
        [only] => view! {
            <span class="flex items-center gap-1.5">
                {face(only)}
                {only.label.clone()}
            </span>
        }
        .into_any(),
        many => {
            let overflow = many.len().saturating_sub(3);
            let faces = many.iter().take(3).map(face).collect_view();
            view! {
                <span class="flex items-center gap-1.5">
                    <AvatarGroup class="-space-x-1 *:data-[slot=avatar]:size-4">
                        {faces}
                    </AvatarGroup>
                    {(overflow > 0)
                        .then(|| {
                            view! {
                                <span class="text-muted-foreground text-xs tabular-nums">"+" {overflow}</span>
                            }
                        })}
                </span>
            }
            .into_any()
        }
    }
}

fn schema() -> Vec<FilterField> {
    let text = |id: &str, label: &str| FilterField::new(id, label);
    let people = TEAM
        .map(|(value, name, img)| FilterOption::new(value, name).icon(move || view! { <Person img=img name=name /> }));
    let nobody = FilterOption::new("unassigned", "Unassigned").icon(|| view! { <Unassigned /> }).exclusive(true);
    vec![
        text("description", "Description").icon(|| view! { <Icon icon=lucide::TYPE_ICON /> }),
        FilterField::new("status", "Status")
            .value_type(FilterValueType::Select)
            .default_operator("is_any_of")
            .icon(|| view! { <Icon icon=lucide::CIRCLE_DOT_ICON /> })
            .options(
                STATUSES.map(|(value, label, dot)| {
                    FilterOption::new(value, label).icon(move || view! { <Dot class=dot /> })
                }),
            )
            .searchable(false)
            .pin_selected(true)
            .render_value(|display| stacked_dots(&display.options)),
        FilterField::new("priority", "Priority")
            .value_type(FilterValueType::Select)
            .default_operator("is")
            .placeholder("Search priority...")
            .icon(|| view! { <Icon icon=lucide::STAR_ICON /> })
            .options(PRIORITIES.map(|(value, label, star)| {
                FilterOption::new(value, label).icon(move || view! { <Star class=cn!("size-3.5", star) /> })
            }))
            .pin_selected(true)
            .render_value(|display| stacked_stars(&display.options)),
        FilterField::new("assignee", "Assignee")
            .value_type(FilterValueType::Multiselect)
            .placeholder("Search people...")
            .icon(|| view! { <Icon icon=lucide::USER_ROUND_CHECK_ICON /> })
            .options(people.into_iter().chain([nobody]))
            .pin_selected(true)
            .sort_selected(FilterSortSelected::Label)
            .class("w-64 [--cascader-max-height:26rem]")
            .render_value(|display| stacked_people(&display.options)),
        FilterField::new("country", "Country")
            .value_type(FilterValueType::Select)
            .default_operator("is_any_of")
            .placeholder("Search countries...")
            .options(COUNTRIES.split(',').map(|name| FilterOption::new(name.to_lowercase().replace(' ', "-"), name)))
            .pin_selected(true)
            .icon(|| view! { <Icon icon=lucide::GLOBE_ICON /> }),
        FilterField::new("contact", "Contact")
            .value_type(FilterValueType::Select)
            .default_operator("is_any_of")
            .placeholder("Search contacts...")
            .load_options(|query, context| search_directory(query, context.cursor))
            .pin_selected(true)
            .icon(|| view! { <Icon icon=lucide::BOOK_USER_ICON /> }),
        FilterField::new("company", "Company").icon(|| view! { <Icon icon=lucide::BUILDING2_ICON /> }).fields([
            text("name", "Name"),
            text("domain", "Domain"),
            FilterField::new("team", "Team")
                .count(26)
                .fields([text("lead", "Lead"), text("size", "Size").value_type(FilterValueType::Number)]),
            FilterField::new("location", "Primary location")
                .count(3)
                .fields([text("city", "City"), text("country", "Country")]),
        ]),
        FilterField::new("score", "Score")
            .value_type(FilterValueType::Number)
            .icon(|| view! { <Icon icon=lucide::HASH_ICON /> }),
        FilterField::new("archived", "Archived")
            .value_type(FilterValueType::Boolean)
            .icon(|| view! { <Icon icon=lucide::ARCHIVE_ICON /> }),
    ]
}

#[component]
pub fn CFilters1() -> impl IntoView {
    let query = RwSignal::new(FilterQuery::new([
        FilterRule::new("seed-1", ["assignee"], "has_any_of").value(vec!["ada", "grace", "alan", "katherine"]),
        FilterRule::new("seed-2", ["priority"], "is").value(vec!["urgent"]),
    ]));
    view! {
        <div class="flex w-full flex-col gap-5">
            <Filters
                fields=schema()
                query=query
                on_query_change=move |change: FilterChange| query.set(change.query)
                show_clear=true
            />
            <pre class="bg-muted dark:bg-muted/60 max-h-80 w-full overflow-auto rounded-md border p-3 text-xs">
                {move || query.get().to_json()}
            </pre>
        </div>
    }
}
