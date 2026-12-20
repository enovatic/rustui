use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButton41() -> impl IntoView {
    let clipboard = use_clipboard(Duration::from_millis(1500));
    view! {
        <Button variant=ButtonVariant::Outline attr:aria-label=move || if clipboard.copied() { "Copied" } else { "Copy" } on:click=move |_| clipboard.copy("https://reui.io")>
            {move || if clipboard.copied() { view! {
                        <Icon icon=lucide::CHECK_ICON decorative=false attr:aria-hidden="true" />
                }.into_any() } else { view! {
                        <Icon icon=lucide::COPY_ICON decorative=false attr:aria-hidden="true" />
            }.into_any() }}
            <span>{move || if clipboard.copied() { "Copied" } else { "Copy" }}</span>
        </Button>
    }
}
