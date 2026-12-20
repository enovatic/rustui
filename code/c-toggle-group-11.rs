use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CToggleGroup11() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <ToggleGroup default_value=["m"] size=ToggleSize::Sm variant=ToggleVariant::Outline>
                <ToggleGroupItem value="s">"S"</ToggleGroupItem>
                <ToggleGroupItem value="m">"M"</ToggleGroupItem>
                <ToggleGroupItem value="l">"L"</ToggleGroupItem>
                <ToggleGroupItem value="xl">"XL"</ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}
