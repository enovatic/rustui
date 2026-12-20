use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSelect8() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="select-fruit">"Favorite Fruit"</FieldLabel>
            <Select items=[("", "Select a fruit"), ("apple", "Apple"), ("banana", "Banana"), ("blueberry", "Blueberry"), ("grapes", "Grapes"), ("pineapple", "Pineapple")]>
                <SelectTrigger id="select-fruit">
                    <SelectValue />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem>"Select a fruit"</SelectItem>
                        <SelectItem value="apple">"Apple"</SelectItem>
                        <SelectItem value="banana">"Banana"</SelectItem>
                        <SelectItem value="blueberry">"Blueberry"</SelectItem>
                        <SelectItem value="grapes">"Grapes"</SelectItem>
                        <SelectItem value="pineapple">"Pineapple"</SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
            <FieldDescription>"Choose your favorite fruit from the list."</FieldDescription>
        </Field>
    }
}
