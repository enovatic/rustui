use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CToggle9() -> impl IntoView {
    let pressed = RwSignal::new(false);
    view! {
        <div class="flex items-center justify-center">
            <Toggle attr:aria-label="Toggle favorite" pressed=pressed on_pressed_change=move |next| pressed.set(next)>
                {move || if pressed.get() { view! {
                            <Icon icon=lucide::HEART_ICON class="fill-current" />
                    }.into_any() } else { view! {
                            <Icon icon=lucide::HEART_ICON />
                }.into_any() }}
            </Toggle>
        </div>
    }
}
