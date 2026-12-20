use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup23() -> impl IntoView {
    view! {
        <ButtonGroup class="**:data-[slot=button]:border-0">
            <Button attr:aria-label="Files">
                <Icon icon=lucide::FILE_ICON decorative=false attr:aria-hidden="true" />
                "Files"
            </Button>
            <ButtonGroupSeparator class="bg-primary/72" />
            <Button attr:aria-label="Folder">
                <Icon icon=lucide::FOLDER_ICON decorative=false attr:aria-hidden="true" />
                "Folder"
            </Button>
            <ButtonGroupSeparator class="bg-primary/72" />
            <Button attr:aria-label="Trash">
                <Icon icon=lucide::IMAGE_ICON decorative=false attr:aria-hidden="true" />
                "Media"
            </Button>
        </ButtonGroup>
    }
}
