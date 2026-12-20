use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSelect33() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select items=[("", "Select a size"), ("sm", "Small"), ("md", "Medium"), ("lg", "Large"), ("xl", "Extra Large")]>
                <SelectTrigger size=SelectSize::Sm>
                    <SelectValue placeholder="Select a size" />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem>"Select a size"</SelectItem>
                        <SelectItem value="sm">"Small"</SelectItem>
                        <SelectItem value="md">"Medium"</SelectItem>
                        <SelectItem value="lg">"Large"</SelectItem>
                        <SelectItem value="xl">"Extra Large"</SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}
