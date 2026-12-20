use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CDropdownMenu3() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-fit")>
                    "Options"
                </DropdownMenuTrigger>
                <DropdownMenuContent>
                    <DropdownMenuGroup>
                        <DropdownMenuItem>
                            <Icon icon=lucide::USER_ICON />
                            "Profile"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::CREDIT_CARD_ICON />
                            "Billing"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::SETTINGS_ICON />
                            "Settings"
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem variant=MenuItemVariant::Destructive>
                        <Icon icon=lucide::LOG_OUT_ICON />
                        "Log out"
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}
