use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CToggleGroup14() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <ToggleGroup default_value=["2"] variant=ToggleVariant::Outline>
                <ToggleGroupItem value="1" attr:aria-label="1 column">
                    <Icon icon=lucide::SQUARE_ICON />
                </ToggleGroupItem>
                <ToggleGroupItem value="2" attr:aria-label="2 columns">
                    <Icon icon=lucide::COLUMNS2_ICON />
                </ToggleGroupItem>
                <ToggleGroupItem value="3" attr:aria-label="3 columns">
                    <Icon icon=lucide::COLUMNS3_ICON />
                </ToggleGroupItem>
                <ToggleGroupItem value="4" attr:aria-label="4 columns">
                    <Icon icon=lucide::LAYOUT_GRID_ICON />
                </ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}
