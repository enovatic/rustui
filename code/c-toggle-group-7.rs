use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CToggleGroup7() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <ToggleGroup default_value=["left"] spacing=1.0>
                <ToggleGroupItem value="left" attr:aria-label="Align left">
                    <Icon icon=lucide::ALIGN_LEFT_ICON />
                </ToggleGroupItem>
                <ToggleGroupItem value="center" attr:aria-label="Align center">
                    <Icon icon=lucide::ALIGN_CENTER_ICON />
                </ToggleGroupItem>
                <ToggleGroupItem value="right" attr:aria-label="Align right">
                    <Icon icon=lucide::ALIGN_RIGHT_ICON />
                </ToggleGroupItem>
                <ToggleGroupItem value="justify" attr:aria-label="Justify">
                    <Icon icon=lucide::MENU_ICON />
                </ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}
