use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup16() -> impl IntoView {
    view! {
        <ButtonGroup class="max-w-xs">
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).attr("aria-label", "Filter")>
                    <Icon icon=lucide::LIST_FILTER_ICON decorative=false attr:aria-hidden="true" />
                    "Filter"
                    <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::Start class="w-40">
                    <DropdownMenuItem>"All Records"</DropdownMenuItem>
                    <DropdownMenuItem>"Recent"</DropdownMenuItem>
                    <DropdownMenuItem>"Archived"</DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
            <Input attr:placeholder="Filter records..." />
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>
                <Icon icon=lucide::XICON decorative=false attr:aria-hidden="true" />
            </Button>
        </ButtonGroup>
    }
}
