use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CToggleGroup8() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <ToggleGroup default_value=["list"] variant=ToggleVariant::Outline>
                <ToggleGroupItem value="list" attr:aria-label="List view">
                    <Icon icon=lucide::LIST_ICON />
                </ToggleGroupItem>
                <ToggleGroupItem value="grid" attr:aria-label="Grid view">
                    <Icon icon=lucide::LAYOUT_GRID_ICON />
                </ToggleGroupItem>
                <ToggleGroupItem value="kanban" attr:aria-label="Kanban view">
                    <Icon icon=lucide::COLUMNS2_ICON />
                </ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}
