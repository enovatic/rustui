use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup22() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline attr:aria-label="Files">
                <Icon icon=lucide::FILE_ICON decorative=false attr:aria-hidden="true" />
                "Files"
            </Button>
            <Button variant=ButtonVariant::Outline disabled=true attr:aria-label="Folder">
                <Icon icon=lucide::FOLDER_ICON decorative=false attr:aria-hidden="true" />
                "Folder"
            </Button>
            <Button variant=ButtonVariant::Outline attr:aria-label="Trash">
                <Icon icon=lucide::TRASH_ICON decorative=false attr:aria-hidden="true" />
                "Trash"
            </Button>
        </ButtonGroup>
    }
}
