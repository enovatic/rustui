use leptos::prelude::*;
use rustui::*;

const ITEMS: [&str; 41] = [
    "Feature",
    "Fix",
    "Bug",
    "Docs",
    "Internal",
    "Mobile",
    "component: Accordion",
    "component: Alert Dialog",
    "component: Autocomplete",
    "component: Avatar",
    "component: Checkbox",
    "component: Checkbox Group",
    "component: Collapsible",
    "component: Combobox",
    "component: Context Menu",
    "component: Dialog",
    "component: Field",
    "component: Fieldset",
    "component: Filterable Menu",
    "component: Form",
    "component: Input",
    "component: Menu",
    "component: Menubar",
    "component: Meter",
    "component: Navigation Menu",
    "component: Number Field",
    "component: Popover",
    "component: Preview Card",
    "component: Progress",
    "component: Radio",
    "component: Scroll Area",
    "component: Select",
    "component: Separator",
    "component: Slider",
    "component: Switch",
    "component: Tabs",
    "component: Toast",
    "component: Toggle",
    "component: Toggle Group",
    "component: Toolbar",
    "component: Tooltip",
];

#[component]
pub fn CAutocomplete11() -> impl IntoView {
    view! {
        <div class="w-full max-w-xs">
            <Autocomplete items=ITEMS>
                <AutocompleteInput
                    size=AutocompleteInputSize::Lg
                    show_trigger=true
                    show_clear=true
                    attr:placeholder="Search items"
                />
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
