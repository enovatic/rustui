use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSelect14() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs items-center gap-2">
            <Select items=[("", "Select a fruit"), ("apple", "Apple"), ("banana", "Banana"), ("blueberry", "Blueberry")]>
                <SelectTrigger class="grow">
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
            <Button>"Submit"</Button>
        </div>
    }
}
