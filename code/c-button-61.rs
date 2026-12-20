use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButton61() -> impl IntoView {
    let theme = RwSignal::new("light".to_string());
    view! {
        <Button variant=ButtonVariant::Outline size=ButtonSize::Icon on:click=move |_| theme.set(if theme.get() == "light" { "dark".to_string() } else { "light".to_string() }) attr:aria-label=move || if theme.get() == "dark" { "Switch to light mode" } else { "Switch to dark mode" }>
            <Icon icon=lucide::SUN_ICON class=Signal::derive(move || cn!("size-4 transition-all duration-300", if theme.get() == "dark" { "scale-0 -rotate-90 opacity-0" } else { "scale-100 rotate-0 opacity-100" })) />
            <Icon icon=lucide::MOON_ICON class=Signal::derive(move || cn!("absolute size-4 transition-all duration-300", if theme.get() == "dark" { "scale-100 rotate-0 opacity-100" } else { "scale-0 rotate-90 opacity-0" })) />
            <span class="sr-only">"Toggle theme"</span>
        </Button>
    }
}
