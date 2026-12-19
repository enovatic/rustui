use futures::channel::oneshot;
use leptos::prelude::*;
use leptos::task::spawn_local;
use rustui::icons::lucide;
use rustui::*;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq)]
struct Developer {
    id: &'static str,
    name: &'static str,
    role: &'static str,
    location: &'static str,
    skills: [&'static str; 5],
    avatar: &'static str,
}

const fn developer(
    (id, name, avatar): (&'static str, &'static str, &'static str),
    (role, location): (&'static str, &'static str),
    skills: [&'static str; 5],
) -> Developer {
    Developer { id, name, role, location, skills, avatar }
}

const DEVELOPERS: [Developer; 25] = [
    developer(
        ("1", "Alex Chen", "https://randomuser.me/api/portraits/men/1.jpg"),
        ("Senior Full-Stack Developer", "San Francisco, CA"),
        ["React", "Node.js", "TypeScript", "AWS", "Docker"],
    ),
    developer(
        ("2", "Sarah Johnson", "https://randomuser.me/api/portraits/women/2.jpg"),
        ("Frontend Architect", "New York, NY"),
        ["Vue.js", "JavaScript", "CSS", "Webpack", "Figma"],
    ),
    developer(
        ("3", "Michael Rodriguez", "https://randomuser.me/api/portraits/men/3.jpg"),
        ("Backend Engineer", "Austin, TX"),
        ["Python", "Django", "PostgreSQL", "Redis", "Kubernetes"],
    ),
    developer(
        ("4", "Emily Wang", "https://randomuser.me/api/portraits/women/4.jpg"),
        ("DevOps Engineer", "Seattle, WA"),
        ["AWS", "Terraform", "Jenkins", "Docker", "Linux"],
    ),
    developer(
        ("5", "David Kim", "https://randomuser.me/api/portraits/men/5.jpg"),
        ("Mobile Developer", "Los Angeles, CA"),
        ["React Native", "Swift", "Kotlin", "Firebase", "GraphQL"],
    ),
    developer(
        ("6", "Lisa Thompson", "https://randomuser.me/api/portraits/women/6.jpg"),
        ("Data Engineer", "Boston, MA"),
        ["Python", "Spark", "Airflow", "Snowflake", "dbt"],
    ),
    developer(
        ("7", "James Wilson", "https://randomuser.me/api/portraits/men/7.jpg"),
        ("Cloud Solutions Architect", "Chicago, IL"),
        ["AWS", "Azure", "Terraform", "Kubernetes", "Microservices"],
    ),
    developer(
        ("8", "Maria Garcia", "https://randomuser.me/api/portraits/women/8.jpg"),
        ("UI/UX Developer", "Miami, FL"),
        ["React", "Figma", "CSS-in-JS", "Storybook", "Accessibility"],
    ),
    developer(
        ("9", "Robert Taylor", "https://randomuser.me/api/portraits/men/9.jpg"),
        ("Machine Learning Engineer", "Denver, CO"),
        ["Python", "TensorFlow", "PyTorch", "MLOps", "Docker"],
    ),
    developer(
        ("10", "Jennifer Lee", "https://randomuser.me/api/portraits/women/10.jpg"),
        ("Blockchain Developer", "San Diego, CA"),
        ["Solidity", "Web3.js", "Ethereum", "Smart Contracts", "Rust"],
    ),
    developer(
        ("11", "Christopher Brown", "https://randomuser.me/api/portraits/men/11.jpg"),
        ("Security Engineer", "Portland, OR"),
        ["Cybersecurity", "Penetration Testing", "OWASP", "SIEM", "Python"],
    ),
    developer(
        ("12", "Amanda Davis", "https://randomuser.me/api/portraits/women/12.jpg"),
        ("Game Developer", "Orlando, FL"),
        ["Unity", "C#", "Unreal Engine", "3D Modeling", "VR/AR"],
    ),
    developer(
        ("13", "Kevin Zhang", "https://randomuser.me/api/portraits/men/13.jpg"),
        ("AI Research Engineer", "Palo Alto, CA"),
        ["Python", "PyTorch", "Transformers", "NLP", "Computer Vision"],
    ),
    developer(
        ("14", "Rachel Green", "https://randomuser.me/api/portraits/women/14.jpg"),
        ("QA Automation Engineer", "Phoenix, AZ"),
        ["Selenium", "Cypress", "Jest", "Python", "Test Automation"],
    ),
    developer(
        ("15", "Daniel Martinez", "https://randomuser.me/api/portraits/men/15.jpg"),
        ("System Administrator", "Dallas, TX"),
        ["Linux", "Windows Server", "Active Directory", "PowerShell", "VMware"],
    ),
    developer(
        ("16", "Sophie Anderson", "https://randomuser.me/api/portraits/women/16.jpg"),
        ("Product Manager", "San Jose, CA"),
        ["Product Strategy", "Agile", "Analytics", "User Research", "Figma"],
    ),
    developer(
        ("17", "Mark Thompson", "https://randomuser.me/api/portraits/men/17.jpg"),
        ("Database Administrator", "Atlanta, GA"),
        ["PostgreSQL", "MySQL", "MongoDB", "Redis", "Performance Tuning"],
    ),
    developer(
        ("18", "Jessica White", "https://randomuser.me/api/portraits/women/18.jpg"),
        ("Technical Writer", "Raleigh, NC"),
        ["Technical Writing", "Markdown", "API Documentation", "Git", "Confluence"],
    ),
    developer(
        ("19", "Andrew Clark", "https://randomuser.me/api/portraits/men/19.jpg"),
        ("Site Reliability Engineer", "Nashville, TN"),
        ["Monitoring", "Incident Response", "Python", "Terraform", "Kubernetes"],
    ),
    developer(
        ("20", "Nicole Taylor", "https://randomuser.me/api/portraits/women/20.jpg"),
        ("Frontend Developer", "Minneapolis, MN"),
        ["Angular", "TypeScript", "RxJS", "SCSS", "Jest"],
    ),
    developer(
        ("21", "Ryan Murphy", "https://randomuser.me/api/portraits/men/21.jpg"),
        ("Backend Developer", "Kansas City, MO"),
        ["Java", "Spring Boot", "Microservices", "MongoDB", "Docker"],
    ),
    developer(
        ("22", "Stephanie Lewis", "https://randomuser.me/api/portraits/women/22.jpg"),
        ("Full-Stack Developer", "Salt Lake City, UT"),
        ["React", "Node.js", "GraphQL", "PostgreSQL", "AWS"],
    ),
    developer(
        ("23", "Brandon Wright", "https://randomuser.me/api/portraits/men/23.jpg"),
        ("Cloud Engineer", "Las Vegas, NV"),
        ["AWS", "Terraform", "Docker", "Kubernetes", "Python"],
    ),
    developer(
        ("24", "Ashley Hall", "https://randomuser.me/api/portraits/women/24.jpg"),
        ("DevOps Engineer", "Columbus, OH"),
        ["CI/CD", "Jenkins", "GitLab", "Docker", "AWS"],
    ),
    developer(
        ("25", "Tyler Young", "https://randomuser.me/api/portraits/men/25.jpg"),
        ("Mobile App Developer", "Tampa, FL"),
        ["Flutter", "Dart", "Firebase", "REST APIs", "Git"],
    ),
];
const DEBOUNCE_MS: u64 = 300;

async fn wait(ms: u64) {
    let (done, finished) = oneshot::channel();
    set_timeout(
        move || {
            let _ = done.send(());
        },
        Duration::from_millis(ms),
    );
    let _ = finished.await;
}

/// Faux service : une latence variable, et une panne de temps en temps.
async fn search_developers(query: &str) -> Result<Vec<Developer>, &'static str> {
    wait((js_sys::Math::random() * 800.0 + 200.0) as u64).await;
    if js_sys::Math::random() < 0.02 || query == "error" {
        return Err("Failed to fetch developers. Please try again.");
    }
    let found = |text: &str| autocomplete_contains(text, query);
    let matches = |person: &Developer| {
        found(person.name)
            || found(person.role)
            || found(person.location)
            || person.skills.iter().any(|skill| found(skill))
    };
    Ok(DEVELOPERS.into_iter().filter(matches).collect())
}

fn initials(name: &str) -> String {
    name.split(' ').filter_map(|word| word.chars().next()).collect()
}

fn developer_item(person: Developer) -> impl IntoView {
    view! {
        <AutocompleteItem value=person.id class="rounded-lg">
            <div class="flex items-center gap-2.5 truncate">
                <Avatar class="size-9">
                    <AvatarImage src=person.avatar alt=person.name />
                    <AvatarFallback>{initials(person.name)}</AvatarFallback>
                </Avatar>
                <div class="min-w-0 flex-1">
                    <div class="truncate font-medium">{person.name}</div>
                    <div class="text-muted-foreground truncate text-sm">{person.role} " • " {person.location}</div>
                </div>
            </div>
        </AutocompleteItem>
    }
}

#[component]
pub fn CAutocomplete9() -> impl IntoView {
    let (query, loading) = (RwSignal::new(String::new()), RwSignal::new(false));
    let (found, error) = (RwSignal::new(Vec::<Developer>::new()), RwSignal::new(None::<&'static str>));
    // Une réponse ne compte que si la recherche n'a pas changé entre-temps.
    let turn = StoredValue::new(0_u32);
    Effect::new(move |_| {
        let query = query.get();
        turn.update_value(|turn| *turn += 1);
        let mine = turn.get_value();
        let is_stale = move || turn.try_get_value() != Some(mine);
        if query.is_empty() {
            found.set(Vec::new());
            loading.set(false);
            return;
        }
        loading.set(true);
        error.set(None);
        spawn_local(async move {
            wait(DEBOUNCE_MS).await;
            if is_stale() {
                return;
            }
            let answer = search_developers(&query).await;
            if is_stale() {
                return;
            }
            error.set(answer.as_ref().err().copied());
            found.set(answer.unwrap_or_default());
            loading.set(false);
        });
    });
    let items = Memo::new(move |_| {
        found.with(|found| found.iter().map(|person| (person.id, person.name)).collect::<Choices>())
    });
    let has_query = Memo::new(move |_| query.with(|query| !query.is_empty()));
    let status = move || {
        if loading.get() {
            return view! {
                <div class="flex items-center gap-2">
                    <Icon icon=lucide::LOADER_CIRCLE_ICON class="size-4 animate-spin" />
                    "Searching developers..."
                </div>
            }
            .into_any();
        }
        let text = match (error.get(), found.with(Vec::len)) {
            (Some(reason), _) => reason.to_string(),
            (None, 0) => format!("No developers found for \"{}\"", query.get()),
            (None, 1) => "1 developer found".to_string(),
            (None, count) => format!("{count} developers found"),
        };
        text.into_any()
    };
    view! {
        <div class="w-full max-w-xs">
            <Autocomplete items filter=false value=query on_value_change=move |text| query.set(text)>
                <AutocompleteInput
                    show_trigger=true
                    show_clear=true
                    attr:placeholder="e.g. John Smith, React, San Francisco"
                />
                <Show when=move || has_query.get()>
                    <AutocompleteContent>
                        <AutocompleteStatus>{status}</AutocompleteStatus>
                        <AutocompleteList>
                            <For each=move || found.get() key=|person| person.id children=developer_item />
                        </AutocompleteList>
                    </AutocompleteContent>
                </Show>
            </Autocomplete>
        </div>
    }
}
