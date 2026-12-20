use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CToggleGroup6() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <ToggleGroup multiple=true orientation=Orientation::Vertical variant=ToggleVariant::Outline spacing=1.0>
                <ToggleGroupItem value="bold" attr:aria-label="Toggle bold">
                    <Icon icon=lucide::BOLD_ICON />
                </ToggleGroupItem>
                <ToggleGroupItem value="italic" attr:aria-label="Toggle italic">
                    <Icon icon=lucide::ITALIC_ICON />
                </ToggleGroupItem>
                <ToggleGroupItem value="underline" attr:aria-label="Toggle underline">
                    <Icon icon=lucide::UNDERLINE_ICON />
                </ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}
