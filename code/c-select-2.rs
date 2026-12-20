use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CSelect2() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Select default_value="" items=[("", "Select an option"), ("dashboard", "Dashboard"), ("activity", "Activity"), ("security", "Security"), ("settings", "Settings")]>
                <SelectTrigger class="w-[200px]">
                    <SelectValue view=|chosen: Values| match chosen.first() {
                            "dashboard" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::LAYOUT_DASHBOARD_ICON class="text-muted-foreground size-4" />
                                    <span>"Dashboard"</span>
                                </span>
                            }.into_any(),
                            "activity" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::ACTIVITY_ICON class="text-muted-foreground size-4" />
                                    <span>"Activity"</span>
                                </span>
                            }.into_any(),
                            "security" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::SHIELD_ICON class="text-muted-foreground size-4" />
                                    <span>"Security"</span>
                                </span>
                            }.into_any(),
                            "settings" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::SETTINGS_ICON class="text-muted-foreground size-4" />
                                    <span>"Settings"</span>
                                </span>
                            }.into_any(),
                            _ => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::SCAN_ICON class="text-muted-foreground size-4" />
                                    <span>"Select an option"</span>
                                </span>
                            }.into_any(),
                        } />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem value="dashboard">
                            <Icon icon=lucide::LAYOUT_DASHBOARD_ICON class="text-muted-foreground size-4" />
                            "Dashboard"
                        </SelectItem>
                        <SelectItem value="activity">
                            <Icon icon=lucide::ACTIVITY_ICON class="text-muted-foreground size-4" />
                            "Activity"
                        </SelectItem>
                        <SelectItem value="security">
                            <Icon icon=lucide::SHIELD_ICON class="text-muted-foreground size-4" />
                            "Security"
                        </SelectItem>
                        <SelectItem value="settings">
                            <Icon icon=lucide::SETTINGS_ICON class="text-muted-foreground size-4" />
                            "Settings"
                        </SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </Field>
    }
}
