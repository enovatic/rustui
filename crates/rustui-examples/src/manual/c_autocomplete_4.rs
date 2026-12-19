use leptos::prelude::*;
use rustui::*;

const ITEMS: [&str; 41] = [
    "feature",
    "fix",
    "bug",
    "docs",
    "internal",
    "mobile",
    "component: accordion",
    "component: alert dialog",
    "component: autocomplete",
    "component: avatar",
    "component: checkbox",
    "component: checkbox group",
    "component: collapsible",
    "component: combobox",
    "component: context menu",
    "component: dialog",
    "component: field",
    "component: fieldset",
    "component: filterable menu",
    "component: form",
    "component: input",
    "component: menu",
    "component: menubar",
    "component: meter",
    "component: navigation menu",
    "component: number field",
    "component: popover",
    "component: preview card",
    "component: progress",
    "component: radio",
    "component: scroll area",
    "component: select",
    "component: separator",
    "component: slider",
    "component: switch",
    "component: tabs",
    "component: toast",
    "component: toggle",
    "component: toggle group",
    "component: toolbar",
    "component: tooltip",
];

#[component]
pub fn CAutocomplete4() -> impl IntoView {
    view! {
        <div class="w-full max-w-xs">
            <Autocomplete items=ITEMS auto_highlight=true>
                <div class="flex flex-col items-start gap-2">
                    <Label html_for="with-label">"Label"</Label>
                    <AutocompleteInput id="with-label" attr:placeholder="e.g. feature" />
                </div>
                <AutocompleteContent>
                    <AutocompleteEmpty>"No items found."</AutocompleteEmpty>
                    <AutocompleteList>
                        {ITEMS
                            .into_iter()
                            .map(|item| view! { <AutocompleteItem value=item>{item}</AutocompleteItem> })
                            .collect_view()}
                    </AutocompleteList>
                </AutocompleteContent>
            </Autocomplete>
        </div>
    }
}
