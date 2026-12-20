use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSelect13() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs items-center gap-2">
            <Input attr:placeholder="Search..." class="flex-1" />
            <Select items=[("", "Filter"), ("all", "All"), ("active", "Active"), ("inactive", "Inactive")]>
                <SelectTrigger class="w-[140px]">
                    <SelectValue />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem>"Filter"</SelectItem>
                        <SelectItem value="all">"All"</SelectItem>
                        <SelectItem value="active">"Active"</SelectItem>
                        <SelectItem value="inactive">"Inactive"</SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </div>
    }
}
