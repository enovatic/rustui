use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CDropdownMenu2() -> impl IntoView {
    view! {
        <div class="grid grid-cols-3 gap-2">
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full")>
                    "Inline start"
                </DropdownMenuTrigger>
                <DropdownMenuContent side=Side::InlineStart>
                    <DropdownMenuGroup>
                        <DropdownMenuItem>"Profile"</DropdownMenuItem>
                        <DropdownMenuItem>"Billing"</DropdownMenuItem>
                        <DropdownMenuItem>"Settings"</DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full")>
                    "Left"
                </DropdownMenuTrigger>
                <DropdownMenuContent side=Side::Left>
                    <DropdownMenuGroup>
                        <DropdownMenuItem>"Profile"</DropdownMenuItem>
                        <DropdownMenuItem>"Billing"</DropdownMenuItem>
                        <DropdownMenuItem>"Settings"</DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full")>
                    "Top"
                </DropdownMenuTrigger>
                <DropdownMenuContent side=Side::Top>
                    <DropdownMenuGroup>
                        <DropdownMenuItem>"Profile"</DropdownMenuItem>
                        <DropdownMenuItem>"Billing"</DropdownMenuItem>
                        <DropdownMenuItem>"Settings"</DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full")>
                    "Bottom"
                </DropdownMenuTrigger>
                <DropdownMenuContent side=Side::Bottom>
                    <DropdownMenuGroup>
                        <DropdownMenuItem>"Profile"</DropdownMenuItem>
                        <DropdownMenuItem>"Billing"</DropdownMenuItem>
                        <DropdownMenuItem>"Settings"</DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full")>
                    "Right"
                </DropdownMenuTrigger>
                <DropdownMenuContent side=Side::Right>
                    <DropdownMenuGroup>
                        <DropdownMenuItem>"Profile"</DropdownMenuItem>
                        <DropdownMenuItem>"Billing"</DropdownMenuItem>
                        <DropdownMenuItem>"Settings"</DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full")>
                    "Inline end"
                </DropdownMenuTrigger>
                <DropdownMenuContent side=Side::InlineEnd>
                    <DropdownMenuGroup>
                        <DropdownMenuItem>"Profile"</DropdownMenuItem>
                        <DropdownMenuItem>"Billing"</DropdownMenuItem>
                        <DropdownMenuItem>"Settings"</DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}
