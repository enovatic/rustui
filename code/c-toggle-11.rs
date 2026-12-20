use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CToggle11() -> impl IntoView {
    let liked = RwSignal::new(false);
    let retweeted = RwSignal::new(false);
    let shared = RwSignal::new(false);
    let bookmarked = RwSignal::new(false);
    view! {
        <div class="flex flex-wrap items-center justify-center gap-2">
            <Toggle variant=ToggleVariant::Outline attr:aria-label="Like" pressed=liked on_pressed_change=move |next| liked.set(next)>
                <Icon icon=lucide::HEART_ICON />
                {move || if liked.get() { "13" } else { "12" }}
            </Toggle>
            <Toggle variant=ToggleVariant::Outline attr:aria-label="Retweet" pressed=retweeted on_pressed_change=move |next| retweeted.set(next)>
                <Icon icon=lucide::REPEAT2_ICON />
                {move || if retweeted.get() { "6" } else { "5" }}
            </Toggle>
            <Toggle variant=ToggleVariant::Outline attr:aria-label="Share" pressed=shared on_pressed_change=move |next| shared.set(next)>
                <Icon icon=lucide::SHARE2_ICON />
                {move || if shared.get() { "4" } else { "3" }}
            </Toggle>
            <Toggle variant=ToggleVariant::Outline attr:aria-label="Bookmark" pressed=bookmarked on_pressed_change=move |next| bookmarked.set(next)>
                <Icon icon=lucide::BOOKMARK_ICON />
                {move || if bookmarked.get() { "9" } else { "8" }}
            </Toggle>
        </div>
    }
}
