use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup3() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline>
                <Icon icon=lucide::FILE_TEXT_ICON decorative=false attr:aria-hidden="true" />
                <Badge variant=BadgeVariant::WarningLight>"Draft"</Badge>
            </Button>
            <Button variant=ButtonVariant::Outline>
                <Icon icon=lucide::PENCIL_ICON decorative=false attr:aria-hidden="true" />
                <span>"Edit"</span>
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>
                <Icon icon=lucide::UPLOAD_ICON decorative=false attr:aria-hidden="true" />
            </Button>
        </ButtonGroup>
    }
}
