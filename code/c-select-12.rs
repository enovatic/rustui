use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSelect12() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select items=[("apple", "Apple"), ("banana", "Banana"), ("blueberry", "Blueberry"), ("grapes", "Grapes"), ("pineapple", "Pineapple"), ("strawberry", "Strawberry"), ("watermelon", "Watermelon")] multiple=true default_values=Values::default()>
                <SelectTrigger class="w-full">
                    <SelectValue view=|chosen: Values| if chosen.is_empty() { Some("Select fruits".to_string()) } else if chosen.len() == 1 { if chosen.first() == "apple" { Some("Apple".to_string()) } else if chosen.first() == "banana" { Some("Banana".to_string()) } else if chosen.first() == "blueberry" { Some("Blueberry".to_string()) } else if chosen.first() == "grapes" { Some("Grapes".to_string()) } else if chosen.first() == "pineapple" { Some("Pineapple".to_string()) } else if chosen.first() == "strawberry" { Some("Strawberry".to_string()) } else if chosen.first() == "watermelon" { Some("Watermelon".to_string()) } else { None } } else { Some(format!("{} fruits selected", chosen.len())) } />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem value="apple">"Apple"</SelectItem>
                        <SelectItem value="banana">"Banana"</SelectItem>
                        <SelectItem value="blueberry">"Blueberry"</SelectItem>
                        <SelectItem value="grapes">"Grapes"</SelectItem>
                        <SelectItem value="pineapple">"Pineapple"</SelectItem>
                        <SelectItem value="strawberry">"Strawberry"</SelectItem>
                        <SelectItem value="watermelon">"Watermelon"</SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}
