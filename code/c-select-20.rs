use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSelect20() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select items=[("", "Select an option"), ("1", "Option 1"), ("2", "Option 2"), ("3", "Option 3")]>
                <SelectTrigger>
                    <SelectValue />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem value="1" class="pr-2! pl-8 [&>span:last-child]:right-auto [&>span:last-child]:left-2">
                            "Option 1"
                        </SelectItem>
                        <SelectItem value="2" class="pr-2! pl-8 [&>span:last-child]:right-auto [&>span:last-child]:left-2">
                            "Option 2"
                        </SelectItem>
                        <SelectItem value="3" class="pr-2! pl-8 [&>span:last-child]:right-auto [&>span:last-child]:left-2">
                            "Option 3"
                        </SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}
