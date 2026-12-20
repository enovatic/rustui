use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CIconTile12() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Empty>
                <EmptyHeader>
                    <EmptyMedia>
                        <IconTile variant=IconTileVariant::Frame size=IconTileSize::Xl attr:aria-hidden="true">
                            <Icon icon=lucide::FOLDER_ICON />
                        </IconTile>
                    </EmptyMedia>
                    <EmptyTitle>"No files yet"</EmptyTitle>
                    <EmptyDescription>
                        "Upload a file to get started. Everything you add shows up here."
                    </EmptyDescription>
                </EmptyHeader>
            </Empty>
        </div>
    }
}
