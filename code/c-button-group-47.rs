use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup47() -> impl IntoView {
    view! {
        <ButtonGroup class="**:data-[slot=button]:border-x-0">
            <Button variant=ButtonVariant::Default>
                <Icon icon=lucide::CHECK_ICON decorative=false attr:aria-hidden="true" />
                "Approve"
            </Button>
            <ButtonGroupSeparator class="bg-primary-foreground/20" />
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Default, ButtonSize::Icon).attr("aria-label", "More approval options")>
                    <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="w-52">
                    <DropdownMenuGroup>
                        <DropdownMenuItem>
                            <Icon icon=lucide::CHECK_CIRCLE_ICON decorative=false attr:aria-hidden="true" />
                            "Approve with Conditions"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::MESSAGE_SQUARE_ICON decorative=false attr:aria-hidden="true" />
                            "Request Changes"
                        </DropdownMenuItem>
                        <DropdownMenuItem variant=MenuItemVariant::Destructive>
                            <Icon icon=lucide::XICON decorative=false attr:aria-hidden="true" />
                            "Reject"
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>
    }
}
