use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CToggleGroup5() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <ToggleGroup default_value=["active"] variant=ToggleVariant::Outline size=ToggleSize::Sm>
                <ToggleGroupItem value="all">"All"</ToggleGroupItem>
                <ToggleGroupItem value="active">"Active"</ToggleGroupItem>
                <ToggleGroupItem value="completed">"Completed"</ToggleGroupItem>
                <ToggleGroupItem value="archived">"Archived"</ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}
