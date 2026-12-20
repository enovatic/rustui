use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup31() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button size=ButtonSize::Sm class="border-primary">
                <Icon icon=lucide::SHARE2_ICON />
                "Share"
            </Button>
            <ButtonGroupText class="text-muted-foreground bg-transparent px-2">"128 Shares"</ButtonGroupText>
        </ButtonGroup>
    }
}
