use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup56() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Xs>
                <Icon icon=lucide::PAPERCLIP_ICON decorative=false attr:aria-hidden="true" />
                "Q4-Product-Roadmap.pdf"
                <span class="opacity-60">
                    "("
                    {"2.4 MB"}
                    {")"}
                </span>
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::IconXs attr:aria-label="Download attachment">
                <Icon icon=lucide::DOWNLOAD_ICON decorative=false attr:aria-hidden="true" />
            </Button>
        </ButtonGroup>
    }
}
