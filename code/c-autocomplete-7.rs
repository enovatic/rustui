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
pub fn CAutocomplete7() -> impl IntoView {
    let value = RwSignal::new(String::new());
    let items = Memo::new(move |_| {
        let query = value.get().to_lowercase();
        ITEMS.into_iter().filter(|item| item.to_lowercase().contains(&query)).collect::<Choices>()
    });
    view! {
        <div class="w-full max-w-xs">
            <Autocomplete items value on_value_change=move |text| value.set(text)>
                <AutocompleteInput show_trigger=true show_clear=true attr:placeholder="e.g. feature" />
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
