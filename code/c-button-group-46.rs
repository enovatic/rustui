use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup46() -> impl IntoView {
    let active = RwSignal::new("1H".to_string());
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm class=Signal::derive(move || cn!("h-7 gap-1.5 px-2.5 text-xs tabular-nums", if active.get() == "1m" { "bg-muted" } else { "" })) on:click=move |_| active.set("1m".to_string())>
                <Icon icon=lucide::CLOCK_ICON decorative=false attr:aria-hidden="true" />
                "1m"
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm class=Signal::derive(move || cn!("h-7 gap-1.5 px-2.5 text-xs tabular-nums", if active.get() == "5m" { "bg-muted" } else { "" })) on:click=move |_| active.set("5m".to_string())>
                <Icon icon=lucide::CLOCK_ICON decorative=false attr:aria-hidden="true" />
                "5m"
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm class=Signal::derive(move || cn!("h-7 gap-1.5 px-2.5 text-xs tabular-nums", if active.get() == "1H" { "bg-muted" } else { "" })) on:click=move |_| active.set("1H".to_string())>
                <Icon icon=lucide::CLOCK_ICON decorative=false attr:aria-hidden="true" />
                "1H"
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm class=Signal::derive(move || cn!("h-7 gap-1.5 px-2.5 text-xs tabular-nums", if active.get() == "1D" { "bg-muted" } else { "" })) on:click=move |_| active.set("1D".to_string())>
                <Icon icon=lucide::CALENDAR_ICON decorative=false attr:aria-hidden="true" />
                "1D"
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm class=Signal::derive(move || cn!("h-7 gap-1.5 px-2.5 text-xs tabular-nums", if active.get() == "1W" { "bg-muted" } else { "" })) on:click=move |_| active.set("1W".to_string())>
                <Icon icon=lucide::CALENDAR_DAYS_ICON decorative=false attr:aria-hidden="true" />
                "1W"
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm class=Signal::derive(move || cn!("h-7 gap-1.5 px-2.5 text-xs tabular-nums", if active.get() == "Auto" { "bg-muted" } else { "" })) on:click=move |_| active.set("Auto".to_string())>
                <Icon icon=lucide::SPARKLES_ICON decorative=false attr:aria-hidden="true" />
                "Auto"
            </Button>
        </ButtonGroup>
    }
}
