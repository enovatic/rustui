use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CDropdownMenu5() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-fit")>
                    "With Submenu"
                </DropdownMenuTrigger>
                <DropdownMenuContent class="w-40">
                    <DropdownMenuGroup>
                        <DropdownMenuItem>"Team"</DropdownMenuItem>
                        <DropdownMenuSub>
                            <DropdownMenuSubTrigger>"Invite users"</DropdownMenuSubTrigger>
                            <DropdownMenuPortal>
                                <DropdownMenuSubContent class="w-32">
                                    <DropdownMenuItem>"Email"</DropdownMenuItem>
                                    <DropdownMenuItem>"Message"</DropdownMenuItem>
                                    <DropdownMenuSeparator />
                                    <DropdownMenuItem>"More…"</DropdownMenuItem>
                                </DropdownMenuSubContent>
                            </DropdownMenuPortal>
                        </DropdownMenuSub>
                        <DropdownMenuItem>
                            "New Team"
                            <DropdownMenuShortcut>"⌘+T"</DropdownMenuShortcut>
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}
