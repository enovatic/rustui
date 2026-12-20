use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSelect3() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select items=[("", "Select an option"), ("apple", "Apple"), ("banana", "Banana"), ("blueberry", "Blueberry"), ("carrot", "Carrot"), ("broccoli", "Broccoli"), ("spinach", "Spinach")]>
                <SelectTrigger>
                    <SelectValue />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectLabel>"Fruits"</SelectLabel>
                        <SelectItem value="apple">"Apple"</SelectItem>
                        <SelectItem value="banana">"Banana"</SelectItem>
                        <SelectItem value="blueberry">"Blueberry"</SelectItem>
                    </SelectGroup>
                    <SelectSeparator />
                    <SelectGroup>
                        <SelectLabel>"Vegetables"</SelectLabel>
                        <SelectItem value="carrot">"Carrot"</SelectItem>
                        <SelectItem value="broccoli">"Broccoli"</SelectItem>
                        <SelectItem value="spinach">"Spinach"</SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}
