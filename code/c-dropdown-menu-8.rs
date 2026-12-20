use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CDropdownMenu8() -> impl IntoView {
    let notifications_email = RwSignal::new(true);
    let theme = RwSignal::new("light".to_string());
    view! {
        <div class="flex items-center justify-center">
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-fit")>
                    "Complex Menu"
                </DropdownMenuTrigger>
                <DropdownMenuContent class="w-56">
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"File"</DropdownMenuLabel>
                        <DropdownMenuItem>
                            <Icon icon=lucide::FILE_ICON />
                            "New File"
                            <DropdownMenuShortcut>"⌘N"</DropdownMenuShortcut>
                        </DropdownMenuItem>
                        <DropdownMenuSub>
                            <DropdownMenuSubTrigger>
                                <Icon icon=lucide::FOLDER_OPEN_ICON />
                                "Open Recent"
                            </DropdownMenuSubTrigger>
                            <DropdownMenuPortal>
                                <DropdownMenuSubContent>
                                    <DropdownMenuItem>"Project Alpha"</DropdownMenuItem>
                                    <DropdownMenuItem>"Project Beta"</DropdownMenuItem>
                                    <DropdownMenuSeparator />
                                    <DropdownMenuItem>"Browse…"</DropdownMenuItem>
                                </DropdownMenuSubContent>
                            </DropdownMenuPortal>
                        </DropdownMenuSub>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"Appearance"</DropdownMenuLabel>
                        <DropdownMenuSub>
                            <DropdownMenuSubTrigger>
                                <Icon icon=lucide::PALETTE_ICON />
                                "Theme"
                            </DropdownMenuSubTrigger>
                            <DropdownMenuPortal>
                                <DropdownMenuSubContent>
                                    <DropdownMenuRadioGroup value=theme on_value_change=move |next| theme.set(next)>
                                        <DropdownMenuRadioItem value="light">"Light"</DropdownMenuRadioItem>
                                        <DropdownMenuRadioItem value="dark">"Dark"</DropdownMenuRadioItem>
                                        <DropdownMenuRadioItem value="system">"System"</DropdownMenuRadioItem>
                                    </DropdownMenuRadioGroup>
                                </DropdownMenuSubContent>
                            </DropdownMenuPortal>
                        </DropdownMenuSub>
                        <DropdownMenuCheckboxItem checked=notifications_email on_checked_change=move |next| notifications_email.set(next)>
                            <Icon icon=lucide::MAIL_ICON />
                            "Email Notifications"
                        </DropdownMenuCheckboxItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem variant=MenuItemVariant::Destructive>
                        <Icon icon=lucide::TRASH_ICON />
                        "Delete"
                        <DropdownMenuShortcut>"⌘⌫"</DropdownMenuShortcut>
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}
