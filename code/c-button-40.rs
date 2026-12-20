use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButton40() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline attr:aria-label="Search (Command K)">
            <Icon icon=lucide::SEARCH_ICON decorative=false attr:aria-hidden="true" />
            <span>"Search"</span>
            <KbdGroup attr:aria-hidden="true">
                <Kbd>"⌘"</Kbd>
                <Kbd>"K"</Kbd>
            </KbdGroup>
        </Button>
    }
}
