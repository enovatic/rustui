use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup19() -> impl IntoView {
    view! {
        <ButtonGroup class="max-w-xs">
            <InputGroup>
                <InputGroupAddon>
                    <Icon icon=lucide::SEARCH_ICON decorative=false attr:aria-hidden="true" />
                </InputGroupAddon>
                <InputGroupInput attr:placeholder="Filter records..." />
            </InputGroup>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon).attr("aria-label", "Filter")>
                    <Icon icon=lucide::ELLIPSIS_VERTICAL_ICON decorative=false attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="w-40">
                    <DropdownMenuItem>"All Records"</DropdownMenuItem>
                    <DropdownMenuItem>"Recent"</DropdownMenuItem>
                    <DropdownMenuItem>"Archived"</DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>
    }
}
