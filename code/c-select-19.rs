use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSelect19() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select default_value="3" items=[("1", "In Progress"), ("2", "Completed"), ("3", "Pending"), ("4", "Cancelled"), ("5", "Rejected")]>
                <SelectTrigger class="w-[200px]">
                    <span class="flex items-center gap-2">
                        "Status:"
                        <SelectValue view=|chosen: Values| match chosen.first() {
                                "1" => view! {
                                    <Badge variant=BadgeVariant::WarningOutline>"In Progress"</Badge>
                                }.into_any(),
                                "2" => view! {
                                    <Badge variant=BadgeVariant::SuccessOutline>"Completed"</Badge>
                                }.into_any(),
                                "3" => view! {
                                    <Badge variant=BadgeVariant::InfoOutline>"Pending"</Badge>
                                }.into_any(),
                                "4" => view! {
                                    <Badge variant=BadgeVariant::PrimaryOutline>"Cancelled"</Badge>
                                }.into_any(),
                                "5" => view! {
                                    <Badge variant=BadgeVariant::DestructiveOutline>"Rejected"</Badge>
                                }.into_any(),
                                _ => "".into_any(),
                            } />
                    </span>
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectItem value="1">
                        <Badge variant=BadgeVariant::WarningOutline>"In Progress"</Badge>
                    </SelectItem>
                    <SelectItem value="2">
                        <Badge variant=BadgeVariant::SuccessOutline>"Completed"</Badge>
                    </SelectItem>
                    <SelectItem value="3">
                        <Badge variant=BadgeVariant::InfoOutline>"Pending"</Badge>
                    </SelectItem>
                    <SelectItem value="4">
                        <Badge variant=BadgeVariant::PrimaryOutline>"Cancelled"</Badge>
                    </SelectItem>
                    <SelectItem value="5">
                        <Badge variant=BadgeVariant::DestructiveOutline>"Rejected"</Badge>
                    </SelectItem>
                </SelectContent>
            </Select>
        </Field>
    }
}
