use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSelect16() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select default_value="read_write" items=[("full_access", "Full access"), ("read_write", "Read and write"), ("read_only", "Read only"), ("no_access", "No access")]>
                <SelectTrigger class="w-[240px] [&_small]:hidden">
                    <SelectValue view=|chosen: Values| match chosen.first() {
                            "full_access" => "Full access",
                            "read_write" => "Read and write",
                            "read_only" => "Read only",
                            "no_access" => "No access",
                            _ => "",
                        } />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem value="full_access" class="[&_svg]:text-primary">
                            <span class="flex flex-col items-start gap-px">
                                <span class="font-medium">"Full access"</span>
                                <small class="text-muted-foreground text-xs">"Can modify list access"</small>
                            </span>
                        </SelectItem>
                        <SelectItem value="read_write" class="[&_svg]:text-primary">
                            <span class="flex flex-col items-start gap-px">
                                <span class="font-medium">"Read and write"</span>
                                <small class="text-muted-foreground text-xs">
                                    "Can edit & publish lists"
                                </small>
                            </span>
                        </SelectItem>
                        <SelectItem value="read_only" class="[&_svg]:text-primary">
                            <span class="flex flex-col items-start gap-px">
                                <span class="font-medium">"Read only"</span>
                                <small class="text-muted-foreground text-xs">"Can only view lists"</small>
                            </span>
                        </SelectItem>
                        <SelectItem value="no_access" class="[&_svg]:text-primary">
                            <span class="flex flex-col items-start gap-px">
                                <span class="font-medium">"No access"</span>
                                <small class="text-muted-foreground text-xs">
                                    "Cannot view or edit lists"
                                </small>
                            </span>
                        </SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}
