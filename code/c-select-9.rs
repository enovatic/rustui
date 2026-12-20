use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSelect9() -> impl IntoView {
    view! {
        <Field class="max-w-xs" attr:data-invalid="true">
            <FieldLabel html_for="select-fruit-invalid">"Favorite Fruit"</FieldLabel>
            <Select items=[("", "Select a fruit"), ("apple", "Apple"), ("banana", "Banana"), ("blueberry", "Blueberry")]>
                <SelectTrigger id="select-fruit-invalid" attr:aria-invalid="true">
                    <SelectValue />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem>"Select a fruit"</SelectItem>
                        <SelectItem value="apple">"Apple"</SelectItem>
                        <SelectItem value="banana">"Banana"</SelectItem>
                        <SelectItem value="blueberry">"Blueberry"</SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
            <FieldError errors=vec!["Please select a valid fruit.".to_string()] />
        </Field>
    }
}
