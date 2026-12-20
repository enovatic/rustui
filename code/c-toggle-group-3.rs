use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CToggleGroup3() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center justify-center gap-4">
            <ToggleGroup size=ToggleSize::Sm default_value=["top"] variant=ToggleVariant::Outline>
                <ToggleGroupItem value="top">"Top"</ToggleGroupItem>
                <ToggleGroupItem value="bottom">"Bottom"</ToggleGroupItem>
            </ToggleGroup>
            <ToggleGroup default_value=["top"] variant=ToggleVariant::Outline>
                <ToggleGroupItem value="top">"Top"</ToggleGroupItem>
                <ToggleGroupItem value="bottom">"Bottom"</ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}
