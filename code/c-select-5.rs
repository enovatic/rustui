use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSelect5() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select items=[("", "Select a fruit"), ("apple", "Apple"), ("banana", "Banana"), ("blueberry", "Blueberry")]>
                <SelectTrigger size=SelectSize::Sm>
                    <SelectValue placeholder="Select a fruit" />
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
        </Field>
    }
}
