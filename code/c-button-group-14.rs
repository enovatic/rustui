use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup14() -> impl IntoView {
    view! {
        <ButtonGroup orientation=ButtonGroupOrientation::Vertical>
            <ButtonGroup orientation=ButtonGroupOrientation::Vertical>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Search">
                    <Icon icon=lucide::SEARCH_ICON decorative=false attr:aria-hidden="true" />
                </Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Copy">
                    <Icon icon=lucide::COPY_ICON decorative=false attr:aria-hidden="true" />
                </Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Share">
                    <Icon icon=lucide::UPLOAD_ICON decorative=false attr:aria-hidden="true" />
                </Button>
            </ButtonGroup>
            <ButtonGroup>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Trash">
                    <Icon icon=lucide::TRASH2_ICON decorative=false attr:aria-hidden="true" />
                </Button>
            </ButtonGroup>
        </ButtonGroup>
    }
}
