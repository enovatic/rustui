use leptos::prelude::*;
use rustui::icons::{IconData, lucide};
use rustui::*;

/// Name of an item and ids of its children.
fn item(id: &str) -> (&'static str, &'static [&'static str]) {
    match id {
        "root" => ("my-project", &["src", "public", "package-json", "readme", "tsconfig"]),
        "src" => ("src", &["app", "components", "lib", "globals-css"]),
        "app" => ("app", &["page-tsx", "layout-tsx", "loading-tsx"]),
        "page-tsx" => ("page.tsx", &[]),
        "layout-tsx" => ("layout.tsx", &[]),
        "loading-tsx" => ("loading.tsx", &[]),
        "components" => ("components", &["button-tsx", "card-tsx", "dialog-tsx"]),
        "button-tsx" => ("button.tsx", &[]),
        "card-tsx" => ("card.tsx", &[]),
        "dialog-tsx" => ("dialog.tsx", &[]),
        "lib" => ("lib", &["utils-ts", "api-ts"]),
        "utils-ts" => ("utils.ts", &[]),
        "api-ts" => ("api.ts", &[]),
        "globals-css" => ("globals.css", &[]),
        "public" => ("public", &["favicon"]),
        "favicon" => ("favicon.ico", &[]),
        "package-json" => ("package.json", &[]),
        "readme" => ("README.md", &[]),
        "tsconfig" => ("tsconfig.json", &[]),
        _ => ("", &[]),
    }
}

/// Icon of a file, from its extension, and its color.
fn file_icon(name: &str) -> (IconData, &'static str) {
    match name.rsplit_once('.').map(|(_, extension)| extension) {
        Some("tsx" | "ts") => (lucide::FILE_CODE_ICON, "text-blue-500"),
        Some("css") => (lucide::PALETTE_ICON, "text-purple-500"),
        Some("json") => (lucide::BRACES_ICON, "text-yellow-500"),
        Some("md") => (lucide::FILE_TEXT_ICON, "text-muted-foreground"),
        _ => (lucide::FILE_ICON, "text-muted-foreground"),
    }
}

#[component]
pub fn CTree5() -> impl IntoView {
    let tree = use_tree(TreeOptions {
        expanded_items: ["src", "app", "components"].map(String::from).to_vec(),
        ..TreeOptions::new("root", item, |(name, _)| name.to_string(), |(_, children)| children.to_vec())
    });
    view! {
        <div class="mx-auto w-full grow place-self-start lg:w-xs">
            <Tree tree=tree>
                <For each=move || tree.items() key=|item| item.id() let:item>
                    <TreeItem item=item.clone()>
                        <TreeItemLabel class="before:bg-background relative before:absolute before:inset-x-0 before:-inset-y-0.5 before:-z-10">
                            <span class="flex items-center gap-2">
                                {
                                    let item = item.clone();
                                    move || {
                                        let (icon, color) = match (item.is_folder(), item.is_expanded()) {
                                            (true, true) => (lucide::FOLDER_OPEN_ICON, "text-amber-500"),
                                            (true, false) => (lucide::FOLDER_ICON, "text-amber-500"),
                                            _ => file_icon(&item.name()),
                                        };
                                        view! { <Icon icon class=cn!("pointer-events-none size-4", color) /> }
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
