use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CToggleGroup12() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <ToggleGroup default_value=["24h"] variant=ToggleVariant::Outline size=ToggleSize::Sm>
                <ToggleGroupItem value="1h">"1H"</ToggleGroupItem>
                <ToggleGroupItem value="6h">"6H"</ToggleGroupItem>
                <ToggleGroupItem value="24h">"24H"</ToggleGroupItem>
                <ToggleGroupItem value="7d">"7D"</ToggleGroupItem>
                <ToggleGroupItem value="30d">"30D"</ToggleGroupItem>
                <ToggleGroupItem value="all">"All"</ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}
