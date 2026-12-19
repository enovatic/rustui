use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

/// Name of an item and ids of its children.
fn item(id: &str) -> (&'static str, &'static [&'static str]) {
    match id {
        "crm" => ("CRM", &["leads", "accounts", "activities", "support"]),
        "leads" => ("Leads", &["new-lead", "contacted-lead", "qualified-lead"]),
        "new-lead" => ("New Lead", &[]),
        "contacted-lead" => ("Contacted Lead", &[]),
        "qualified-lead" => ("Qualified Lead", &[]),
        "accounts" => ("Accounts", &["acme-corp", "globex-inc"]),
        "acme-corp" => ("Acme Corp", &["acme-contacts", "acme-opportunities"]),
        "acme-contacts" => ("Contacts", &["john-smith", "jane-doe"]),
        "john-smith" => ("John Smith", &[]),
        "jane-doe" => ("Jane Doe", &[]),
        "acme-opportunities" => ("Opportunities", &["website-redesign", "annual-maintenance"]),
        "website-redesign" => ("Website Redesign", &[]),
        "annual-maintenance" => ("Annual Maintenance", &[]),
        "globex-inc" => ("Globex Inc", &["globex-contacts", "globex-opportunities"]),
        "globex-contacts" => ("Contacts", &["alice-johnson"]),
        "alice-johnson" => ("Alice Johnson", &[]),
        "globex-opportunities" => ("Opportunities", &["cloud-migration"]),
        "cloud-migration" => ("Cloud Migration", &[]),
        "activities" => ("Activities", &["calls", "meetings", "emails"]),
        "calls" => ("Calls", &[]),
        "meetings" => ("Meetings", &[]),
        "emails" => ("Emails", &[]),
        "support" => ("Support", &["open-tickets", "closed-tickets"]),
        "open-tickets" => ("Open Tickets", &[]),
        "closed-tickets" => ("Closed Tickets", &[]),
        _ => ("", &[]),
    }
}

#[component]
pub fn CTree4() -> impl IntoView {
    let tree = use_tree(TreeOptions {
        expanded_items: ["leads", "accounts", "activities"].map(String::from).to_vec(),
        ..TreeOptions::new("crm", item, |(name, _)| name.to_string(), |(_, children)| children.to_vec())
    });
    view! {
        <div class="mx-auto w-full grow place-self-start lg:w-xs">
            <Tree
                tree=tree
                toggle_icon_type=TreeToggleIcon::PlusMinus
                class="relative before:absolute before:inset-0 before:-ms-1.25 before:bg-[repeating-linear-gradient(to_right,transparent_0,transparent_calc(var(--tree-indent)-1px),var(--border)_calc(var(--tree-indent)-1px),var(--border)_calc(var(--tree-indent)))]"
            >
                <For each=move || tree.items() key=|item| item.id() let:item>
                    <TreeItem item=item.clone()>
                        <TreeItemLabel class="before:bg-background relative before:absolute before:inset-x-0 before:-inset-y-0.5 before:-z-10">
                            <span class="ms-1 flex items-center gap-2">
                                {
                                    let item = item.clone();
                                    move || {
                                        let icon = match (item.is_folder(), item.is_expanded()) {
                                            (true, true) => lucide::FOLDER_OPEN_ICON,
                                            (true, false) => lucide::FOLDER_ICON,
                                            _ => lucide::FILE_ICON,
                                        };
                                        view! { <Icon icon class="text-muted-foreground pointer-events-none size-4" /> }
                                    }
                                }
                                {item.name()}
                            </span>
                        </TreeItemLabel>
                    </TreeItem>
                </For>
            </Tree>
        </div>
    }
}
