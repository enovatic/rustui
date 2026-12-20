use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CDropdownMenu15() -> impl IntoView {
    view! {
        <div class="flex shrink-0 items-center gap-2">
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Default, ButtonSize::Sm)>
                    <Icon icon=lucide::PLUS_ICON decorative=false attr:aria-hidden="true" />
                    "New"
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="w-40" side_offset=12.0>
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"Create"</DropdownMenuLabel>
                        <DropdownMenuGroup>
                            <DropdownMenuItem>
                                <Icon icon=lucide::USER_PLUS_ICON decorative=false class="size-4 opacity-60" attr:aria-hidden="true" />
                                "New Customer"
                            </DropdownMenuItem>
                            <DropdownMenuItem>
                                <Icon icon=lucide::SHOPPING_CART_ICON decorative=false class="size-4 opacity-60" attr:aria-hidden="true" />
                                "New Order"
                            </DropdownMenuItem>
                            <DropdownMenuItem>
                                <Icon icon=lucide::FILE_TEXT_ICON decorative=false class="size-4 opacity-60" attr:aria-hidden="true" />
                                "New Invoice"
                            </DropdownMenuItem>
                        </DropdownMenuGroup>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem>
                            <Icon icon=lucide::UPLOAD_ICON decorative=false class="size-4 opacity-60" attr:aria-hidden="true" />
                            "Import Data"
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
            <Separator orientation=Orientation::Vertical class="my-auto h-4" />
            <DropdownMenu>
                <DropdownMenuTrigger>
                    <Avatar class="size-6">
                        <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                        <AvatarFallback>"AJ"</AvatarFallback>
                    </Avatar>
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End side_offset=12.0 class="w-56">
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>
                            <div class="flex flex-col">
                                <span class="text-foreground text-sm">"Alex Johnson"</span>
                                <span class="text-muted-foreground text-xs">"alex@example.com"</span>
                            </div>
                        </DropdownMenuLabel>
                        <DropdownMenuSeparator />
                        <DropdownMenuGroup>
                            <DropdownMenuItem>
                                <Icon icon=lucide::USER_ICON decorative=false class="size-4 opacity-60" attr:aria-hidden="true" />
                                "Profile"
                            </DropdownMenuItem>
                            <DropdownMenuItem>
                                <Icon icon=lucide::CREDIT_CARD_ICON decorative=false class="size-4 opacity-60" attr:aria-hidden="true" />
                                "Billing"
                            </DropdownMenuItem>
                            <DropdownMenuItem>
                                <Icon icon=lucide::SETTINGS_ICON decorative=false class="size-4 opacity-60" attr:aria-hidden="true" />
                                "Settings"
                            </DropdownMenuItem>
                        </DropdownMenuGroup>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem variant=MenuItemVariant::Destructive>
                            <Icon icon=lucide::LOG_OUT_ICON decorative=false attr:aria-hidden="true" />
                            "Sign out"
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}
