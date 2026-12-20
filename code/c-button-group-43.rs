use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup43() -> impl IntoView {
    let active = RwSignal::new(None::<String>);
    view! {
        <ButtonGroup>
            <Button variant=Signal::derive(move || if active.get().as_deref() == Some("buy") { ButtonVariant::Default } else { ButtonVariant::Outline }) on:click=move |_| active.set(if active.get().as_deref() == Some("buy") { None } else { Some("buy".to_string()) })>
                <Icon icon=lucide::TRENDING_UP_ICON decorative=false attr:aria-hidden="true" />
                "Buy"
            </Button>
            <Button variant=Signal::derive(move || if active.get().as_deref() == Some("hold") { ButtonVariant::Default } else { ButtonVariant::Outline }) on:click=move |_| active.set(if active.get().as_deref() == Some("hold") { None } else { Some("hold".to_string()) })>
                <Icon icon=lucide::MINUS_ICON decorative=false attr:aria-hidden="true" />
                "Hold"
            </Button>
            <Button variant=Signal::derive(move || if active.get().as_deref() == Some("sell") { ButtonVariant::Default } else { ButtonVariant::Outline }) on:click=move |_| active.set(if active.get().as_deref() == Some("sell") { None } else { Some("sell".to_string()) })>
                <Icon icon=lucide::TRENDING_DOWN_ICON decorative=false attr:aria-hidden="true" />
                "Sell"
            </Button>
        </ButtonGroup>
    }
}
