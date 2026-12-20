use futures::channel::oneshot;
use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;
use std::time::Duration;

#[derive(Clone)]
struct Person {
    value: String,
    name: String,
    img: String,
}

const TEAM: [(&str, &str, &str, &str); 8] = [
    ("ada", "Ada Lovelace", "women/1", "Engineering"),
    ("grace", "Grace Hopper", "women/2", "Engineering"),
    ("alan", "Alan Turing", "men/3", "Research"),
    ("katherine", "Katherine Johnson", "women/4", "Research"),
    ("edsger", "Edsger Dijkstra", "men/5", "Platform"),
    ("barbara", "Barbara Liskov", "women/6", "Platform"),
    ("tim", "Tim Berners-Lee", "men/7", "Design"),
    ("margaret", "Margaret Hamilton", "women/8", "Design"),
];

/// Annuaire de 5 000 personnes, resté sur le serveur.
fn directory() -> impl Iterator<Item = Person> {
    (0..5000).map(|index| Person {
        value: format!("u-{index}"),
        name: format!("Contact {}", index + 1),
        img: format!("{}/{}", if index % 2 == 0 { "women" } else { "men" }, index % 90),
    })
}

async fn wait(milliseconds: u64) {
    let (done, wait) = oneshot::channel();
    set_timeout(move || _ = done.send(()), Duration::from_millis(milliseconds));
    _ = wait.await;
}

#[component]
fn Face(img: String, #[prop(into)] name: String) -> impl IntoView {
    let initials = name.split(' ').filter_map(|part| part.chars().next()).collect::<String>();
    view! {
        <Avatar class="size-5">
            <AvatarImage src=format!("https://randomuser.me/api/portraits/{img}.jpg") alt=name />
            <AvatarFallback class="text-[10px]">{initials.clone()}</AvatarFallback>
        </Avatar>
    }
}

/// La personne entière suit l'option : la puce y retrouve le visage sans autre recherche.
fn to_option(person: Person) -> FilterOption {
    let Person { value, name, img } = person.clone();
    FilterOption::new(value, name.clone())
        .icon(move || view! { <Face img=img.clone() name=name.clone() /> })
        .data(person)
}

/// Une page de 25 contacts.
async fn search_directory(query: String, cursor: Option<String>) -> Result<FilterLoadResult, String> {
    wait(280).await;
    let needle = query.trim().to_lowercase();
    let matches = directory().filter(|person| person.name.to_lowercase().contains(&needle)).collect::<Vec<_>>();
    let start = cursor.and_then(|cursor| cursor.parse().ok()).unwrap_or(0);
    let next = start + 25;
    let more = (next < matches.len()).then(|| next.to_string());
    let page = matches.into_iter().skip(start).take(25).map(to_option).collect::<Vec<_>>();
    Ok(FilterLoadResult::new(page).next_cursor(more))
}

/// Noms d'identifiants enregistrés, que personne n'a encore cherchés.
async fn fetch_people(ids: Vec<String>) -> Result<Vec<FilterOption>, String> {
    wait(240).await;
    Ok(directory().filter(|person| ids.contains(&person.value)).map(to_option).collect())
}

/// Trois visages au plus, puis le nombre de ceux qui restent.
fn stacked_faces(options: &[FilterOption]) -> AnyView {
    let people = options.iter().filter_map(|option| option.data_as::<Person>().cloned()).collect::<Vec<_>>();
    let face = |person: &Person| view! { <Face img=person.img.clone() name=person.name.clone() /> };
    match &people[..] {
        [] => "anyone".into_any(),
        [only] => view! {
            <span class="flex items-center gap-1.5">
                {face(only)}
                {only.name.clone()}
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
    vec![
        FilterField::new("assignee", "Assignee")
            .value_type(FilterValueType::Multiselect)
            .class("w-56")
            .options(TEAM.map(|(value, name, img, role)| {
                let person = Person { value: value.to_string(), name: name.to_string(), img: img.to_string() };
                to_option(person).description(role)
            }))
            .render_value(|display| stacked_faces(&display.options))
            .icon(|| view! { <Icon icon=lucide::USER_ROUND_CHECK_ICON /> }),
        FilterField::new("contact", "Contact")
            .value_type(FilterValueType::Select)
            .default_operator("is_any_of")
            .placeholder("Search 5,000 contacts...")
            .load_options(|query, context| search_directory(query, context.cursor))
            .resolve_values(fetch_people)
            .render_value(|display| {
                // Les identifiants sont là avant les noms : le nombre fait patienter.
                if !display.values.is_empty() && display.options.is_empty() {
                    return (display.labels.value_count)(display.values.len()).into_any();
                }
                stacked_faces(&display.options)
            })
            .icon(|| view! { <Icon icon=lucide::BOOK_USER_ICON /> }),
        FilterField::new("company", "Company").icon(|| view! { <Icon icon=lucide::BUILDING2_ICON /> }),
    ]
}

fn seed() -> FilterQuery {
    FilterQuery::new([FilterRule::new("seed-1", ["assignee"], "has_any_of").value(vec![
        "ada",
        "grace",
        "alan",
        "katherine",
    ])])
}

/// Une vue enregistrée ne contient que des identifiants.
fn saved_view() -> FilterQuery {
    FilterQuery::new([
        FilterRule::new("saved-1", ["assignee"], "has_any_of").value(vec!["edsger", "barbara", "tim"]),
        FilterRule::new("saved-2", ["contact"], "is_any_of").value(vec!["u-41", "u-1200", "u-3311", "u-4802"]),
    ])
}

#[component]
pub fn CFilters4() -> impl IntoView {
    let query = RwSignal::new(seed());
    view! {
        <div class="flex w-full flex-col gap-4">
            <Filters
                fields=schema()
                query=query
                on_query_change=move |change: FilterChange| query.set(change.query)
                show_clear=true
            />
            <div class="flex flex-wrap items-center gap-2">
                <Button variant=ButtonVariant::Outline on:click=move |_| query.set(saved_view())>
                    "Restore saved view"
                </Button>
                <Button variant=ButtonVariant::Ghost on:click=move |_| query.set(seed())>
                    "Reset"
                </Button>
            </div>
        </div>
    }
}
