use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CToggle14() -> impl IntoView {
    let muted = RwSignal::new(false);
    view! {
        <div class="flex items-center justify-center">
            <Toggle size=ToggleSize::Lg variant=ToggleVariant::Outline attr:aria-label="Toggle mute" pressed=muted on_pressed_change=move |next| muted.set(next)>
                {move || if muted.get() { view! {
                            <Icon icon=lucide::VOLUME_OFF_ICON />
                    }.into_any() } else { view! {
                            <Icon icon=lucide::VOLUME2_ICON />
                }.into_any() }}
                {move || if muted.get() { "Muted" } else { "Sound" }}
            </Toggle>
        </div>
    }
}
