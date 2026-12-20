use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CToggleGroup15() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <ToggleGroup default_value=["asc"] variant=ToggleVariant::Outline size=ToggleSize::Sm>
                <ToggleGroupItem value="asc" attr:aria-label="Sort ascending">
                    <Icon icon=lucide::ARROW_UP_ICON />
                    "Ascending"
                </ToggleGroupItem>
                <ToggleGroupItem value="desc" attr:aria-label="Sort descending">
                    <Icon icon=lucide::ARROW_DOWN_ICON />
                    "Descending"
                </ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}
