use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CToggle8() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center justify-center gap-4">
            <div class="flex items-center gap-3">
                <span class="text-muted-foreground w-16 text-sm">"Small"</span>
                <Toggle variant=ToggleVariant::Outline size=ToggleSize::Sm attr:aria-label="Toggle star small">
                    <Icon icon=lucide::STAR_ICON />
                </Toggle>
            </div>
            <div class="flex items-center gap-3">
                <span class="text-muted-foreground w-16 text-sm">"Default"</span>
                <Toggle variant=ToggleVariant::Outline size=ToggleSize::Default attr:aria-label="Toggle star default">
                    <Icon icon=lucide::STAR_ICON />
                </Toggle>
            </div>
            <div class="flex items-center gap-3">
                <span class="text-muted-foreground w-16 text-sm">"Large"</span>
                <Toggle variant=ToggleVariant::Outline size=ToggleSize::Lg attr:aria-label="Toggle star large">
                    <Icon icon=lucide::STAR_ICON />
                </Toggle>
            </div>
        </div>
    }
}
