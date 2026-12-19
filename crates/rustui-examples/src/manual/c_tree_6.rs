use leptos::prelude::*;
use rustui::*;

#[derive(Clone, Copy)]
struct Person {
    name: &'static str,
    role: &'static str,
    photo: &'static str,
    reports: &'static [&'static str],
}

impl Person {
    fn avatar(self) -> String {
        format!("https://images.unsplash.com/photo-{}?w=96&h=96&dpr=2&q=80", self.photo)
    }

    fn initials(self) -> String {
        self.name.split(' ').filter_map(|word| word.chars().next()).collect()
    }
}

fn person(id: &str) -> Person {
    let (name, role, photo, reports): (_, _, _, &[_]) = match id {
        "company" => ("Acme Inc.", "", "", &["ceo"]),
        "ceo" => ("Sarah Chen", "CEO", "1494790108377-be9c29b29330", &["cto", "coo", "cfo"]),
        "cto" => ("Alex Johnson", "CTO", "1535713875002-d1d0cf377fde", &["eng-lead", "design-lead"]),
        "coo" => ("Emma Wilson", "COO", "1438761681033-6461ffad8d80", &["ops-mgr", "hr-mgr"]),
        "cfo" => ("David Kim", "CFO", "1507003211169-0a1dd7228f2d", &["finance-mgr"]),
        "eng-lead" => ("Michael Rodriguez", "Engineering Lead", "1472099645785-5658abf4ff4e", &["dev-1", "dev-2"]),
        "design-lead" => ("Lisa Park", "Design Lead", "1534528741775-53994a69daeb", &[]),
        "ops-mgr" => ("James Brown", "Operations Manager", "1500648767791-00dcc994a43e", &[]),
        "hr-mgr" => ("Amy Taylor", "HR Manager", "1580489944761-15a19d654956", &[]),
        "finance-mgr" => ("Robert Davis", "Finance Manager", "1519345182560-3f2917c472ef", &[]),
        "dev-1" => ("Tom Harris", "Senior Developer", "1506794778202-cad84cf45f1d", &[]),
        "dev-2" => ("Nina Patel", "Developer", "1544005313-94ddf0286df2", &[]),
        _ => ("", "", "", &[]),
    };
    Person { name, role, photo, reports }
}

#[component]
pub fn CTree6() -> impl IntoView {
    let tree = use_tree(TreeOptions {
        expanded_items: ["ceo", "cto"].map(String::from).to_vec(),
        ..TreeOptions::new("company", person, |person| person.name.to_string(), |person| person.reports.to_vec())
    });
    view! {
        <div class="mx-auto w-full grow place-self-start lg:w-xs">
            <Tree tree=tree indent=24>
                <For each=move || tree.items() key=|item| item.id() let:item>
                    {
                        let person = item.data();
                        view! {
                            <TreeItem item>
                                <TreeItemLabel class="gap-2 py-1">
                                    <Avatar class="size-6 shrink-0">
                                        <AvatarImage src=person.avatar() alt=person.name />
                                        <AvatarFallback class="text-[9px]">{person.initials()}</AvatarFallback>
                                    </Avatar>
                                    <span class="flex flex-col items-start">
                                        <span class="text-sm leading-tight">{person.name}</span>
                                        <span class="text-muted-foreground text-[10px] leading-tight">
                                            {person.role}
                                        </span>
                                    </span>
                                </TreeItemLabel>
                            </TreeItem>
                        }
                    }
                </For>
            </Tree>
        </div>
    }
}
