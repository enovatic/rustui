use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CToggleGroup4() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <ToggleGroup variant=ToggleVariant::Outline spacing=2.0 default_value=["week"]>
                <ToggleGroupItem value="day">"Day"</ToggleGroupItem>
                <ToggleGroupItem value="week">"Week"</ToggleGroupItem>
                <ToggleGroupItem value="month">"Month"</ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}
