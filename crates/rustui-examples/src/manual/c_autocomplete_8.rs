use leptos::prelude::*;
use rustui::*;

struct User {
    id: &'static str,
    name: &'static str,
    position: &'static str,
    avatar: &'static str,
}

struct Team {
    name: &'static str,
    users: &'static [User],
}

const fn user(id: &'static str, name: &'static str, position: &'static str, avatar: &'static str) -> User {
    User { id, name, position, avatar }
}

/// Dans chaque équipe, les personnes absentes viennent en dernier.
static TEAMS: [Team; 6] = [
    Team {
        name: "Management Team",
        users: &[
            user("lucas-lee", "Lucas Lee", "CEO", "https://randomuser.me/api/portraits/men/19.jpg"),
            user("charlotte-walker", "Charlotte Walker", "CTO", "https://randomuser.me/api/portraits/women/20.jpg"),
            user(
                "benjamin-hall",
                "Benjamin Hall",
                "VP of Engineering",
                "https://randomuser.me/api/portraits/men/21.jpg",
            ),
            user("amelia-allen", "Amelia Allen", "VP of Marketing", "https://randomuser.me/api/portraits/women/22.jpg"),
        ],
    },
    Team {
        name: "Development Team",
        users: &[
            user("john-doe", "John Doe", "Senior Frontend Developer", "https://randomuser.me/api/portraits/men/1.jpg"),
            user("jane-smith", "Jane Smith", "Full Stack Developer", "https://randomuser.me/api/portraits/women/2.jpg"),
            user("mike-wilson", "Mike Wilson", "Backend Developer", "https://randomuser.me/api/portraits/men/3.jpg"),
            user("david-brown", "David Brown", "Mobile Developer", "https://randomuser.me/api/portraits/men/5.jpg"),
            user("lisa-garcia", "Lisa Garcia", "UI/UX Developer", "https://randomuser.me/api/portraits/women/6.jpg"),
            user(
                "sarah-johnson",
                "Sarah Johnson",
                "DevOps Engineer",
                "https://randomuser.me/api/portraits/women/4.jpg",
            ),
        ],
    },
    Team {
        name: "Design Team",
        users: &[
            user("alex-martinez", "Alex Martinez", "Lead UX Designer", "https://randomuser.me/api/portraits/men/7.jpg"),
            user("emma-davis", "Emma Davis", "UI Designer", "https://randomuser.me/api/portraits/women/8.jpg"),
            user("chris-taylor", "Chris Taylor", "Product Designer", "https://randomuser.me/api/portraits/men/9.jpg"),
            user(
                "olivia-anderson",
                "Olivia Anderson",
                "Visual Designer",
                "https://randomuser.me/api/portraits/women/10.jpg",
            ),
        ],
    },
    Team {
        name: "Marketing Team",
        users: &[
            user("james-moore", "James Moore", "Marketing Manager", "https://randomuser.me/api/portraits/men/11.jpg"),
            user(
                "sophia-white",
                "Sophia White",
                "Content Marketing Specialist",
                "https://randomuser.me/api/portraits/women/12.jpg",
            ),
            user(
                "william-harris",
                "William Harris",
                "Digital Marketing Specialist",
                "https://randomuser.me/api/portraits/men/13.jpg",
            ),
            user(
                "ava-martin",
                "Ava Martin",
                "Social Media Manager",
                "https://randomuser.me/api/portraits/women/14.jpg",
            ),
        ],
    },
    Team {
        name: "Sales Team",
        users: &[
            user(
                "ethan-thompson",
                "Ethan Thompson",
                "Sales Director",
                "https://randomuser.me/api/portraits/men/15.jpg",
            ),
            user("mia-garcia", "Mia Garcia", "Account Executive", "https://randomuser.me/api/portraits/women/16.jpg"),
            user(
                "noah-martinez",
                "Noah Martinez",
                "Sales Representative",
                "https://randomuser.me/api/portraits/men/17.jpg",
            ),
            user(
                "isabella-rodriguez",
                "Isabella Rodriguez",
                "Business Development Manager",
                "https://randomuser.me/api/portraits/women/18.jpg",
            ),
        ],
    },
    Team {
        name: "Support Team",
        users: &[
            user(
                "henry-young",
                "Henry Young",
                "Customer Success Manager",
                "https://randomuser.me/api/portraits/men/23.jpg",
            ),
            user(
                "grace-king",
                "Grace King",
                "Technical Support Specialist",
                "https://randomuser.me/api/portraits/women/24.jpg",
            ),
            user(
                "lily-lopez",
                "Lily Lopez",
                "Help Desk Technician",
                "https://randomuser.me/api/portraits/women/26.jpg",
            ),
            user(
                "sebastian-wright",
                "Sebastian Wright",
                "Customer Support Representative",
                "https://randomuser.me/api/portraits/men/25.jpg",
            ),
        ],
    },
];

fn initials(name: &str) -> String {
    name.split(' ').filter_map(|word| word.chars().next()).collect()
}

/// Personnes dont le nom, l'équipe ou le poste contient la recherche.
fn matching(query: &str) -> Choices {
    let found = |text: &str| query.is_empty() || autocomplete_contains(text, query);
    TEAMS
        .iter()
        .flat_map(|team| team.users.iter().map(move |user| (team, user)))
        .filter(|(team, user)| found(user.name) || found(team.name) || found(user.position))
        .map(|(_, user)| (user.id, user.name))
        .collect()
}

fn user_item(user: &'static User) -> impl IntoView {
    view! {
        <AutocompleteItem value=user.id class="flex items-center gap-2.5 rounded-lg">
            <Avatar class="size-9">
                <AvatarImage src=user.avatar alt=user.name />
                <AvatarFallback>{initials(user.name)}</AvatarFallback>
            </Avatar>
            <div class="min-w-0 flex-1">
                <div class="truncate font-medium">{user.name}</div>
                <div class="text-muted-foreground truncate text-sm">{user.position}</div>
            </div>
        </AutocompleteItem>
    }
}

fn team_group(team: &'static Team) -> impl IntoView {
    let ids: Vec<_> = team.users.iter().map(|user| user.id).collect();
    view! {
        <AutocompleteGroup items=ids class="py-0">
            <AutocompleteGroupLabel class="bg-background text-muted-foreground sticky top-0 z-10 me-1.5 py-2.5 text-xs font-medium">
                {team.name}
            </AutocompleteGroupLabel>
            {team.users.iter().map(user_item).collect_view()}
        </AutocompleteGroup>
    }
}

#[component]
pub fn CAutocomplete8() -> impl IntoView {
    let (value, open) = (RwSignal::new(String::new()), RwSignal::new(false));
    let items = Memo::new(move |_| value.with(|query| matching(query)));
    let is_empty = Memo::new(move |_| items.with(|Choices(found)| found.is_empty()));
    view! {
        <div class="w-full max-w-xs">
            <Autocomplete
                items
                filter=false
                value
                on_value_change=move |text| value.set(text)
                open
                on_open_change=move |next| open.set(next)
            >
                <AutocompleteInput attr:placeholder="e.g. John, Developer, Marketing" />
                <Show when=move || open.get()>
                    <AutocompleteContent class="pt-0">
                        {move || {
                            if is_empty.get() {
                                view! { <AutocompleteEmpty>"No matching users found."</AutocompleteEmpty> }.into_any()
                            } else {
                                view! {
                                    <AutocompleteList class="not-empty:py-0">
                                        {TEAMS.iter().map(team_group).collect_view()}
                                    </AutocompleteList>
                                }
                                    .into_any()
                            }
                        }}
                    </AutocompleteContent>
                </Show>
            </Autocomplete>
        </div>
    }
}
