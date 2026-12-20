use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButton42() -> impl IntoView {
    let clipboard = use_clipboard(Duration::from_millis(1500));
    view! {
        <Tooltip>
            <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon).attr("aria-label", Signal::derive(move || if clipboard.copied() { "Copied".to_string() } else { "Copy".to_string() })).on_click(move || clipboard.copy("https://reui.io"))>
                {move || if clipboard.copied() { view! {
                            <Icon icon=lucide::CHECK_ICON decorative=false attr:aria-hidden="true" />
                    }.into_any() } else { view! {
                            <Icon icon=lucide::COPY_ICON decorative=false attr:aria-hidden="true" />
                }.into_any() }}
            </TooltipTrigger>
            <TooltipContent>{move || if clipboard.copied() { "Copied" } else { "Copy link" }}</TooltipContent>
        </Tooltip>
    }
}
