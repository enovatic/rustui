use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup21() -> impl IntoView {
    view! {
        <ButtonGroup class="max-w-xs">
            <InputGroup>
                <InputGroupAddon>
                    <Icon icon=lucide::FILE_ICON decorative=false attr:aria-hidden="true" />
                </InputGroupAddon>
                <InputGroupInput attr:placeholder="Enter file name..." />
            </InputGroup>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon).attr("aria-label", "Filter")>
                    <Icon icon=lucide::PLUS_ICON decorative=false attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="w-40">
                    <DropdownMenuItem>"New File"</DropdownMenuItem>
                    <DropdownMenuItem>"New Folder"</DropdownMenuItem>
                    <DropdownMenuItem>"New Workspace"</DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>
    }
}
