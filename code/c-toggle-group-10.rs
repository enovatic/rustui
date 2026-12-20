use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CToggleGroup10() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <ToggleGroup default_value=["light"] variant=ToggleVariant::Outline>
                <ToggleGroupItem value="light" attr:aria-label="Light theme">
                    <Icon icon=lucide::SUN_ICON />
                    "Light"
                </ToggleGroupItem>
                <ToggleGroupItem value="dark" attr:aria-label="Dark theme">
                    <Icon icon=lucide::MOON_ICON />
                    "Dark"
                </ToggleGroupItem>
                <ToggleGroupItem value="system" attr:aria-label="System theme">
                    <Icon icon=lucide::MONITOR_ICON />
                    "System"
                </ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}
