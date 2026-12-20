use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CToggle10() -> impl IntoView {
    let pressed = RwSignal::new(false);
    view! {
        <div class="flex items-center justify-center">
            <Toggle variant=ToggleVariant::Outline attr:aria-label="Toggle bookmark" pressed=pressed on_pressed_change=move |next| pressed.set(next)>
                {move || if pressed.get() { view! {
                            <Icon icon=lucide::BOOKMARK_CHECK_ICON class="fill-current" />
                    }.into_any() } else { view! {
                            <Icon icon=lucide::BOOKMARK_ICON />
                }.into_any() }}
                {move || if pressed.get() { "Bookmarked" } else { "Bookmark" }}
            </Toggle>
        </div>
    }
}
