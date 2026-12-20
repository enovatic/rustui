use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSelect30() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select default_value="none" items=[("none", "No Priority"), ("urgent", "Urgent"), ("high", "High"), ("medium", "Medium"), ("low", "Low")]>
                <SelectTrigger class="w-[200px]">
                    <SelectValue view=|chosen: Values| match chosen.first() {
                            "none" => view! {
                                <span class="flex items-center gap-2">
                                    <Badge variant=BadgeVariant::Outline size=BadgeSize::Sm>
                                        "No Priority"
                                    </Badge>
                                </span>
                            }.into_any(),
                            "urgent" => view! {
                                <span class="flex items-center gap-2">
                                    <Badge variant=BadgeVariant::Destructive size=BadgeSize::Sm>
                                        "Urgent"
                                    </Badge>
                                </span>
                            }.into_any(),
                            "high" => view! {
                                <span class="flex items-center gap-2">
                                    <Badge variant=BadgeVariant::Warning size=BadgeSize::Sm>"High"</Badge>
                                </span>
                            }.into_any(),
                            "medium" => view! {
                                <span class="flex items-center gap-2">
                                    <Badge variant=BadgeVariant::WarningLight size=BadgeSize::Sm>
                                        "Medium"
                                    </Badge>
                                </span>
                            }.into_any(),
                            "low" => view! {
                                <span class="flex items-center gap-2">
                                    <Badge variant=BadgeVariant::Info size=BadgeSize::Sm>"Low"</Badge>
                                </span>
                            }.into_any(),
                            _ => "".into_any(),
                        } />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem value="none">
                            <span class="flex items-center gap-2">
                                <Badge variant=BadgeVariant::Outline size=BadgeSize::Sm>"No Priority"</Badge>
                            </span>
                        </SelectItem>
                        <SelectItem value="urgent">
                            <span class="flex items-center gap-2">
                                <Badge variant=BadgeVariant::Destructive size=BadgeSize::Sm>"Urgent"</Badge>
                            </span>
                        </SelectItem>
                        <SelectItem value="high">
                            <span class="flex items-center gap-2">
                                <Badge variant=BadgeVariant::Warning size=BadgeSize::Sm>"High"</Badge>
                            </span>
                        </SelectItem>
                        <SelectItem value="medium">
                            <span class="flex items-center gap-2">
                                <Badge variant=BadgeVariant::WarningLight size=BadgeSize::Sm>"Medium"</Badge>
                            </span>
                        </SelectItem>
                        <SelectItem value="low">
                            <span class="flex items-center gap-2">
                                <Badge variant=BadgeVariant::Info size=BadgeSize::Sm>"Low"</Badge>
                            </span>
                        </SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}
