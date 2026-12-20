use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CToggle4() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center justify-center gap-4">
            <div class="flex items-center gap-2">
                <Button size=ButtonSize::Sm variant=ButtonVariant::Outline>"Button"</Button>
                <Toggle variant=ToggleVariant::Outline size=ToggleSize::Sm attr:aria-label="Small toggle">
                    "Toggle"
                </Toggle>
            </div>
            <div class="flex items-center gap-2">
                <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>
                    <Icon icon=lucide::BOLD_ICON />
                </Button>
                <Toggle variant=ToggleVariant::Outline attr:aria-label="Toggle bold icon">
                    <Icon icon=lucide::BOLD_ICON />
                </Toggle>
            </div>
        </div>
    }
}
