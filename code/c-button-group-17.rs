use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup17() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline>
                <Icon icon=lucide::MESSAGE_CIRCLE_ICON decorative=false attr:aria-hidden="true" />
                <span>"Conversation"</span>
            </Button>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon)>
                    <Icon icon=lucide::ELLIPSIS_VERTICAL_ICON decorative=false attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="w-56">
                    <DropdownMenuGroup>
                        <DropdownMenuItem>
                            <Icon icon=lucide::VOLUME_XICON decorative=false attr:aria-hidden="true" />
                            "Mute Conversation"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::CHECK_ICON decorative=false attr:aria-hidden="true" />
                            "Mark as Read"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::ALERT_TRIANGLE_ICON decorative=false attr:aria-hidden="true" />
                            "Report Conversation"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::USER_ROUND_XICON decorative=false attr:aria-hidden="true" />
                            "Block User"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::UPLOAD_ICON decorative=false attr:aria-hidden="true" />
                            "Share Conversation"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::COPY_ICON decorative=false attr:aria-hidden="true" />
                            "Copy Link"
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuGroup>
                        <DropdownMenuItem variant=MenuItemVariant::Destructive>
                            <Icon icon=lucide::TRASH_ICON decorative=false attr:aria-hidden="true" />
                            "Delete Conversation"
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>
    }
}
