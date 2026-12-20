use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CDropdownMenu4() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-fit")>
                    "Shortcuts"
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::Start class="w-40">
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"My Account"</DropdownMenuLabel>
                        <DropdownMenuItem>
                            "Profile"
                            <DropdownMenuShortcut>"⇧⌘P"</DropdownMenuShortcut>
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            "Billing"
                            <DropdownMenuShortcut>"⌘B"</DropdownMenuShortcut>
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            "Settings"
                            <DropdownMenuShortcut>"⌘S"</DropdownMenuShortcut>
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem>
                        "Log out"
                        <DropdownMenuShortcut>"⇧⌘Q"</DropdownMenuShortcut>
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}
