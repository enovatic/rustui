use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CToggleGroup2() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <ToggleGroup variant=ToggleVariant::Outline default_value=["all"]>
                <ToggleGroupItem value="all" attr:aria-label="Toggle all">"All"</ToggleGroupItem>
                <ToggleGroupItem value="missed" attr:aria-label="Toggle missed">"Missed"</ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}
