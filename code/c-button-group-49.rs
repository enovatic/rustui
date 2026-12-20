use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup49() -> impl IntoView {
    let active = RwSignal::new("dashboard".to_string());
    view! {
        <ButtonGroup orientation=ButtonGroupOrientation::Vertical>
            <Button variant=ButtonVariant::Outline class=Signal::derive(move || cn!("justify-start", if active.get() == "dashboard" { "bg-muted" } else { "" })) on:click=move |_| active.set("dashboard".to_string())>
                <Icon icon=lucide::LAYOUT_DASHBOARD_ICON decorative=false attr:aria-hidden="true" />
                "Dashboard"
            </Button>
            <Button variant=ButtonVariant::Outline class=Signal::derive(move || cn!("justify-start", if active.get() == "analytics" { "bg-muted" } else { "" })) on:click=move |_| active.set("analytics".to_string())>
                <Icon icon=lucide::BAR_CHART2_ICON decorative=false attr:aria-hidden="true" />
                "Analytics"
            </Button>
            <Button variant=ButtonVariant::Outline class=Signal::derive(move || cn!("justify-start", if active.get() == "settings" { "bg-muted" } else { "" })) on:click=move |_| active.set("settings".to_string())>
                <Icon icon=lucide::SETTINGS_ICON decorative=false attr:aria-hidden="true" />
                "Settings"
            </Button>
            <Button variant=ButtonVariant::Outline class=Signal::derive(move || cn!("justify-start", if active.get() == "help" { "bg-muted" } else { "" })) on:click=move |_| active.set("help".to_string())>
                <Icon icon=lucide::CIRCLE_HELP_ICON decorative=false attr:aria-hidden="true" />
                "Help"
            </Button>
        </ButtonGroup>
    }
}
