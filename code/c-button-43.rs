use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButton43() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <Button size=ButtonSize::Icon variant=ButtonVariant::Outline attr:aria-label=move || if open.get() { "Close menu" } else { "Open menu" } attr:aria-expanded=move || open.get().to_string() on:click=move |_| open.set(!open.get())>
            <span class="relative flex size-4 items-center justify-center">
                <Icon icon=lucide::MENU_ICON decorative=false attr:aria-hidden="true" class=Signal::derive(move || cn!("absolute size-4 transition-all duration-200", if open.get() { "scale-75 rotate-90 opacity-0" } else { "scale-100 rotate-0 opacity-100" })) />
                <Icon icon=lucide::XICON decorative=false attr:aria-hidden="true" class=Signal::derive(move || cn!("absolute size-4 transition-all duration-200", if open.get() { "scale-100 rotate-0 opacity-100" } else { "scale-75 -rotate-90 opacity-0" })) />
            </span>
        </Button>
    }
}
