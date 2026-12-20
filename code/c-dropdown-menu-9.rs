use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CDropdownMenu9() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-52")>
                    <div class="gap-1.5 flex items-center">
                        <Avatar class="size-5">
                            <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                            <AvatarFallback>"AJ"</AvatarFallback>
                        </Avatar>
                        <span class="text-sm font-medium">"Alex Johnson"</span>
                    </div>
                    <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false class="ml-auto size-4 opacity-60" attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent class="w-56" align=Align::End side_offset=8.0>
                    <DropdownMenuGroup>
                        <DropdownMenuLabel class="flex items-center gap-2 py-2">
                            <Avatar class="size-8">
                                <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                                <AvatarFallback>"AJ"</AvatarFallback>
                            </Avatar>
                            <div class="flex flex-col">
                                <span class="text-foreground text-sm font-medium">"Alex Johnson"</span>
                                <span class="text-muted-foreground text-xs font-normal">
                                    "alex@example.com"
                                </span>
                            </div>
                        </DropdownMenuLabel>
                        <DropdownMenuSeparator />
                        <DropdownMenuGroup>
                            <DropdownMenuItem>
                                <Icon icon=lucide::USER_ICON decorative=false attr:aria-hidden="true" />
                                "Profile"
                                <DropdownMenuShortcut>"⇧⌘P"</DropdownMenuShortcut>
                            </DropdownMenuItem>
                            <DropdownMenuItem>
                                <Icon icon=lucide::CREDIT_CARD_ICON decorative=false attr:aria-hidden="true" />
                                "Billing"
                            </DropdownMenuItem>
                            <DropdownMenuItem>
                                <Icon icon=lucide::SETTINGS_ICON decorative=false attr:aria-hidden="true" />
                                "Settings"
                                <DropdownMenuShortcut>"⌘S"</DropdownMenuShortcut>
                            </DropdownMenuItem>
                        </DropdownMenuGroup>
                        <DropdownMenuSeparator />
                        <DropdownMenuGroup>
                            <DropdownMenuItem>
                                <Icon icon=lucide::USERS_ICON decorative=false attr:aria-hidden="true" />
                                "Team"
                            </DropdownMenuItem>
                            <DropdownMenuItem>
                                <Icon icon=lucide::PLUS_ICON decorative=false attr:aria-hidden="true" />
                                "Invite Members"
                            </DropdownMenuItem>
                        </DropdownMenuGroup>
                        <DropdownMenuSeparator />
                        <DropdownMenuGroup>
                            <DropdownMenuItem>
                                <Icon icon=lucide::LIFE_BUOY_ICON decorative=false attr:aria-hidden="true" />
                                "Support"
                            </DropdownMenuItem>
                            <DropdownMenuItem>
                                <Icon icon=lucide::BOOK_OPEN_ICON decorative=false attr:aria-hidden="true" />
                                "Documentation"
                            </DropdownMenuItem>
                        </DropdownMenuGroup>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem variant=MenuItemVariant::Destructive>
                            <Icon icon=lucide::LOG_OUT_ICON decorative=false attr:aria-hidden="true" />
                            "Log out"
                            <DropdownMenuShortcut>"⇧⌘Q"</DropdownMenuShortcut>
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}
