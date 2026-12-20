use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSelect26() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select default_value="all" items=[("all", "All Status"), ("active", "Active"), ("inactive", "Inactive"), ("pending", "Pending"), ("archived", "Archived")]>
                <SelectTrigger>
                    <SelectValue view=|chosen: Values| match chosen.first() {
                            "all" => view! {
                                <span class="flex items-center gap-2">
                                    <span>"All Status"</span>
                                </span>
                            }.into_any(),
                            "active" => view! {
                                <span class="flex items-center gap-2">
                                    <span class="size-2 shrink-0 rounded-full bg-green-500" />
                                    <span>"Active"</span>
                                </span>
                            }.into_any(),
                            "inactive" => view! {
                                <span class="flex items-center gap-2">
                                    <span class="size-2 shrink-0 rounded-full bg-red-500" />
                                    <span>"Inactive"</span>
                                </span>
                            }.into_any(),
                            "pending" => view! {
                                <span class="flex items-center gap-2">
                                    <span class="size-2 shrink-0 rounded-full bg-yellow-500" />
                                    <span>"Pending"</span>
                                </span>
                            }.into_any(),
                            "archived" => view! {
                                <span class="flex items-center gap-2">
                                    <span class="size-2 shrink-0 rounded-full bg-gray-400" />
                                    <span>"Archived"</span>
                                </span>
                            }.into_any(),
                            _ => "".into_any(),
                        } />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem value="all">
                            <span class="flex items-center gap-2">
                                <span>"All Status"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="active">
                            <span class="flex items-center gap-2">
                                <span class="size-2 shrink-0 rounded-full bg-green-500" />
                                <span>"Active"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="inactive">
                            <span class="flex items-center gap-2">
                                <span class="size-2 shrink-0 rounded-full bg-red-500" />
                                <span>"Inactive"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="pending">
                            <span class="flex items-center gap-2">
                                <span class="size-2 shrink-0 rounded-full bg-yellow-500" />
                                <span>"Pending"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="archived">
                            <span class="flex items-center gap-2">
                                <span class="size-2 shrink-0 rounded-full bg-gray-400" />
                                <span>"Archived"</span>
                            </span>
                        </SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}
