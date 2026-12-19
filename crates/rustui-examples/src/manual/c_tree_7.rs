use leptos::prelude::*;
use rustui::*;

/// Name of an item and ids of its children.
fn item(id: &str) -> (&'static str, &'static [&'static str]) {
    match id {
        "permissions" => ("All Permissions", &["users", "content", "billing", "api"]),
        "users" => ("User Management", &["users-view", "users-create", "users-edit", "users-delete"]),
        "users-view" => ("View users", &[]),
        "users-create" => ("Create users", &[]),
        "users-edit" => ("Edit users", &[]),
        "users-delete" => ("Delete users", &[]),
        "content" => ("Content Management", &["content-view", "content-publish", "content-delete"]),
        "content-view" => ("View content", &[]),
        "content-publish" => ("Publish content", &[]),
        "content-delete" => ("Delete content", &[]),
        "billing" => ("Billing", &["billing-view", "billing-manage"]),
        "billing-view" => ("View invoices", &[]),
        "billing-manage" => ("Manage subscriptions", &[]),
        "api" => ("API Access", &["api-read", "api-write"]),
        "api-read" => ("Read access", &[]),
        "api-write" => ("Write access", &[]),
        _ => ("", &[]),
    }
}

#[component]
pub fn CTree7() -> impl IntoView {
    let checked = RwSignal::new(
        ["users-view", "content-view", "content-publish", "billing-view", "api-read"].map(String::from).to_vec(),
    );
    let toggle = move |id: &String| {
        checked.update(|checked| match checked.iter().position(|checked| checked == id) {
            Some(index) => drop(checked.remove(index)),
            None => checked.push(id.clone()),
        });
    };
    let tree = use_tree(TreeOptions {
        expanded_items: ["users", "content"].map(String::from).to_vec(),
        ..TreeOptions::new("permissions", item, |(name, _)| name.to_string(), |(_, children)| children.to_vec())
    });
    view! {
        <div class="mx-auto w-full grow place-self-start lg:w-xs">
            <Tree tree=tree indent=24 toggle_icon_type=TreeToggleIcon::PlusMinus>
                <For each=move || tree.items() key=|item| item.id() let:item>
                    <TreeItem item=item.clone()>
                        <TreeItemLabel class="not-in-data-[folder=true]:ps-5">
                            <span class="flex items-center gap-2">
                                {(!item.is_folder())
                                    .then(|| {
                                        let id = StoredValue::new(item.id());
                                        view! {
                                            <Checkbox
                                                checked=Memo::new(move |_| id.with_value(|id| checked.read().contains(id)))
                                                on_checked_change=move |_| id.with_value(toggle)
                                                class="size-3.5"
                                                on:click=|ev| ev.stop_propagation()
                                            />
                                        }
                                    })}
                                {item.name()}
                            </span>
                        </TreeItemLabel>
                    </TreeItem>
                </For>
            </Tree>
        </div>
    }
}
