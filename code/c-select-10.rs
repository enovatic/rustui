use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSelect10() -> impl IntoView {
    view! {
        <Field class="max-w-xs" attr:data-disabled="true">
            <Select items=[("", "Select a fruit"), ("apple", "Apple"), ("banana", "Banana"), ("blueberry", "Blueberry"), ("grapes", "Grapes"), ("pineapple", "Pineapple")] disabled=true>
                <SelectTrigger>
                    <SelectValue />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem>"Select a fruit"</SelectItem>
                        <SelectItem value="apple">"Apple"</SelectItem>
                        <SelectItem value="banana">"Banana"</SelectItem>
                        <SelectItem value="blueberry">"Blueberry"</SelectItem>
                        <SelectItem value="grapes" disabled=true>"Grapes"</SelectItem>
                        <SelectItem value="pineapple">"Pineapple"</SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}
