use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CButtonGroup27() -> impl IntoView {
    view! {
        <ButtonGroup class="max-w-xs">
            <Select default_value="2" items=[("1", "In Progress"), ("2", "Completed"), ("3", "Pending"), ("4", "Cancelled"), ("5", "Rejected")]>
                <SelectTrigger class="min-w-36">
                    <SelectValue view=|chosen: Values| match chosen.first() {
                            "1" => view! {
                                <span class="flex items-center gap-2">
                                    <span class=cn!("size-1.5 rounded-full", "bg-violet-500") />
                                    <span>"In Progress"</span>
                                </span>
                            }.into_any(),
                            "2" => view! {
                                <span class="flex items-center gap-2">
                                    <span class=cn!("size-1.5 rounded-full", "bg-green-500") />
                                    <span>"Completed"</span>
                                </span>
                            }.into_any(),
                            "3" => view! {
                                <span class="flex items-center gap-2">
                                    <span class=cn!("size-1.5 rounded-full", "bg-primary") />
                                    <span>"Pending"</span>
                                </span>
                            }.into_any(),
                            "4" => view! {
                                <span class="flex items-center gap-2">
                                    <span class=cn!("size-1.5 rounded-full", "bg-yellow-500") />
                                    <span>"Cancelled"</span>
                                </span>
                            }.into_any(),
                            "5" => view! {
                                <span class="flex items-center gap-2">
                                    <span class=cn!("size-1.5 rounded-full", "bg-destructive") />
                                    <span>"Rejected"</span>
                                </span>
                            }.into_any(),
                            _ => "".into_any(),
                        } />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem value="1">
                            <span class="flex items-center gap-2">
                                <span class=cn!("size-1.5 rounded-full", "bg-violet-500") />
                                <span>"In Progress"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="2">
                            <span class="flex items-center gap-2">
                                <span class=cn!("size-1.5 rounded-full", "bg-green-500") />
                                <span>"Completed"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="3">
                            <span class="flex items-center gap-2">
                                <span class=cn!("size-1.5 rounded-full", "bg-primary") />
                                <span>"Pending"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="4">
                            <span class="flex items-center gap-2">
                                <span class=cn!("size-1.5 rounded-full", "bg-yellow-500") />
                                <span>"Cancelled"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="5">
                            <span class="flex items-center gap-2">
                                <span class=cn!("size-1.5 rounded-full", "bg-destructive") />
                                <span>"Rejected"</span>
                            </span>
                        </SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
            <Input attr:placeholder="Search tasks..." />
        </ButtonGroup>
    }
}
