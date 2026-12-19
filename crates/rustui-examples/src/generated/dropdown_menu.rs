// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/dropdown-menu (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CDropdownMenu1() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-fit")>
                    "Open"
                </DropdownMenuTrigger>
                <DropdownMenuContent>
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"My Account"</DropdownMenuLabel>
                        <DropdownMenuItem>"Profile"</DropdownMenuItem>
                        <DropdownMenuItem>"Billing"</DropdownMenuItem>
                        <DropdownMenuItem>"Settings"</DropdownMenuItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuGroup>
                        <DropdownMenuItem>"GitHub"</DropdownMenuItem>
                        <DropdownMenuItem>"Support"</DropdownMenuItem>
                        <DropdownMenuItem disabled=true>"API"</DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}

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

#[component]
pub fn CDropdownMenu6() -> impl IntoView {
    let show_status_bar = RwSignal::new(true);
    let show_activity_bar = RwSignal::new(false);
    let show_panel = RwSignal::new(false);
    view! {
        <div class="flex items-center justify-center">
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-fit")>
                    "Checkboxes"
                </DropdownMenuTrigger>
                <DropdownMenuContent class="min-w-40">
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"Appearance"</DropdownMenuLabel>
                        <DropdownMenuCheckboxItem checked=show_status_bar on_checked_change=move |next| show_status_bar.set(next)>
                            <Icon icon=lucide::LAYOUT_ICON />
                            "Status Bar"
                        </DropdownMenuCheckboxItem>
                        <DropdownMenuCheckboxItem checked=show_activity_bar on_checked_change=move |next| show_activity_bar.set(next) disabled=true>
                            <Icon icon=lucide::ACTIVITY_ICON />
                            "Activity Bar"
                        </DropdownMenuCheckboxItem>
                        <DropdownMenuCheckboxItem checked=show_panel on_checked_change=move |next| show_panel.set(next)>
                            <Icon icon=lucide::PANEL_LEFT_ICON />
                            "Panel"
                        </DropdownMenuCheckboxItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}

#[component]
pub fn CDropdownMenu7() -> impl IntoView {
    let position = RwSignal::new("bottom".to_string());
    view! {
        <div class="flex items-center justify-center">
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-fit")>
                    "Radio Group"
                </DropdownMenuTrigger>
                <DropdownMenuContent>
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"Panel Position"</DropdownMenuLabel>
                        <DropdownMenuRadioGroup value=position on_value_change=move |next| position.set(next)>
                            <DropdownMenuRadioItem value="top">
                                <Icon icon=lucide::ARROW_UP_ICON />
                                "Top"
                            </DropdownMenuRadioItem>
                            <DropdownMenuRadioItem value="bottom">
                                <Icon icon=lucide::ARROW_DOWN_ICON />
                                "Bottom"
                            </DropdownMenuRadioItem>
                            <DropdownMenuRadioItem value="right" disabled=true>
                                <Icon icon=lucide::ARROW_RIGHT_ICON />
                                "Right"
                            </DropdownMenuRadioItem>
                        </DropdownMenuRadioGroup>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}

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

#[component]
pub fn CDropdownMenu11() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon).with_class("relative")>
                    <Icon icon=lucide::BELL_ICON decorative=false attr:aria-hidden="true" />
                    <Badge variant=BadgeVariant::Destructive size=BadgeSize::Sm class="absolute -top-1.5 -right-2 rounded-full px-1" attr:aria-hidden="true">
                        "8"
                    </Badge>
                </DropdownMenuTrigger>
                <DropdownMenuContent class="w-80" align=Align::End side_offset=8.0>
                    <DropdownMenuGroup>
                        <DropdownMenuLabel class="flex items-center justify-between">
                            <span>"Notifications"</span>
                            <button class="text-foreground text-xs font-normal underline-offset-2 hover:underline">
                                "Mark all as read"
                            </button>
                        </DropdownMenuLabel>
                        <DropdownMenuSeparator />
                        <DropdownMenuGroup>
                            <DropdownMenuItem class="flex items-start gap-2 py-1">
                                <Avatar class="mt-0.5 size-6 shrink-0">
                                    <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah" />
                                    <AvatarFallback>"SC"</AvatarFallback>
                                </Avatar>
                                <div class="flex flex-1 flex-col gap-px">
                                    <p class="leading-snug">
                                        <span class="font-medium">"Sarah"</span>
                                        " "
                                        <span class="text-muted-foreground">"commented on"</span>
                                        " "
                                        <span class="font-medium">"Design System v2"</span>
                                    </p>
                                    <span class="text-muted-foreground">"2 min ago"</span>
                                </div>
                            </DropdownMenuItem>
                            <DropdownMenuItem class="flex items-start gap-2 py-1">
                                <Avatar class="mt-0.5 size-6 shrink-0">
                                    <AvatarImage src="https://images.unsplash.com/photo-1507003211169-0a1dd7228f2d?w=96&h=96&dpr=2&q=80" alt="James Wilson" />
                                    <AvatarFallback>"JW"</AvatarFallback>
                                </Avatar>
                                <div class="flex flex-1 flex-col gap-px">
                                    <p class="leading-snug">
                                        <span class="font-medium">"James Wilson"</span>
                                        " "
                                        <span class="text-muted-foreground">"shared"</span>
                                        " "
                                        <span class="font-medium">"Q4 Report"</span>
                                    </p>
                                    <span class="text-muted-foreground">"1 hour ago"</span>
                                </div>
                                <span class="bg-primary mt-2 size-1.5 shrink-0 rounded-full" />
                            </DropdownMenuItem>
                            <DropdownMenuItem class="flex items-start gap-2 py-1">
                                <Avatar class="mt-0.5 size-6 shrink-0">
                                    <AvatarImage src="https://images.unsplash.com/photo-1438761681033-6461ffad8d80?w=96&h=96&dpr=2&q=80" alt="Emily Davis" />
                                    <AvatarFallback>"ED"</AvatarFallback>
                                </Avatar>
                                <div class="flex flex-1 flex-col gap-px">
                                    <p class="leading-snug">
                                        <span class="font-medium">"Emily Davis"</span>
                                        " "
                                        <span class="text-muted-foreground">"invited you to"</span>
                                        " "
                                        <span class="font-medium">"Project Alpha"</span>
                                    </p>
                                    <span class="text-muted-foreground">"3 hours ago"</span>
                                </div>
                            </DropdownMenuItem>
                        </DropdownMenuGroup>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem class="justify-center">"View all notifications"</DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}

#[component]
pub fn CDropdownMenu12() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon)>
                    <Icon icon=lucide::ELLIPSIS_VERTICAL_ICON decorative=false attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent class="w-48" align=Align::End>
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"Actions"</DropdownMenuLabel>
                        <DropdownMenuItem>
                            <Icon icon=lucide::PENCIL_ICON decorative=false attr:aria-hidden="true" />
                            "Edit"
                            <DropdownMenuShortcut>"⌘E"</DropdownMenuShortcut>
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::COPY_ICON decorative=false attr:aria-hidden="true" />
                            "Duplicate"
                            <DropdownMenuShortcut>"⌘D"</DropdownMenuShortcut>
                        </DropdownMenuItem>
                        <DropdownMenuSub>
                            <DropdownMenuSubTrigger>
                                <Icon icon=lucide::ARROW_RIGHT_ICON decorative=false attr:aria-hidden="true" />
                                "Move to"
                            </DropdownMenuSubTrigger>
                            <DropdownMenuPortal>
                                <DropdownMenuSubContent>
                                    <DropdownMenuItem>
                                        <Icon icon=lucide::FOLDER_ICON decorative=false attr:aria-hidden="true" />
                                        "Projects"
                                    </DropdownMenuItem>
                                    <DropdownMenuItem>
                                        <Icon icon=lucide::ARCHIVE_ICON decorative=false attr:aria-hidden="true" />
                                        "Archive"
                                    </DropdownMenuItem>
                                    <DropdownMenuItem>
                                        <Icon icon=lucide::STAR_ICON decorative=false attr:aria-hidden="true" />
                                        "Favorites"
                                    </DropdownMenuItem>
                                </DropdownMenuSubContent>
                            </DropdownMenuPortal>
                        </DropdownMenuSub>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuGroup>
                        <DropdownMenuItem>
                            <Icon icon=lucide::SHARE2_ICON decorative=false attr:aria-hidden="true" />
                            "Share"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::LINK_ICON decorative=false attr:aria-hidden="true" />
                            "Copy Link"
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem variant=MenuItemVariant::Destructive>
                        <Icon icon=lucide::TRASH_ICON decorative=false attr:aria-hidden="true" />
                        "Delete"
                        <DropdownMenuShortcut>"⌘⌫"</DropdownMenuShortcut>
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}

#[component]
pub fn CDropdownMenu13() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-fit gap-2")>
                    <Icon icon=lucide::SHARE2_ICON decorative=false attr:aria-hidden="true" />
                    "Share"
                </DropdownMenuTrigger>
                <DropdownMenuContent class="w-48" align=Align::Start>
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"Share via"</DropdownMenuLabel>
                        <DropdownMenuItem>
                            <Icon icon=lucide::MAIL_ICON decorative=false attr:aria-hidden="true" />
                            "Email"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::MESSAGE_CIRCLE_ICON decorative=false attr:aria-hidden="true" />
                            "Message"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::LINK_ICON decorative=false attr:aria-hidden="true" />
                            "Copy Link"
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"Export as"</DropdownMenuLabel>
                        <DropdownMenuItem>
                            <Icon icon=lucide::FILE_TEXT_ICON decorative=false attr:aria-hidden="true" />
                            "PDF"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::FILE_SPREADSHEET_ICON decorative=false attr:aria-hidden="true" />
                            "CSV"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::IMAGE_ICON decorative=false attr:aria-hidden="true" />
                            "PNG"
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem>
                        <Icon icon=lucide::PRINTER_ICON decorative=false attr:aria-hidden="true" />
                        "Print"
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}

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

#[component]
pub fn CDropdownMenu16() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Icon).with_class("-me-1.5").attr("aria-label", "More options")>
                <Icon icon=lucide::MORE_HORIZONTAL_ICON decorative=false attr:aria-hidden="true" />
            </DropdownMenuTrigger>
            <DropdownMenuContent align=Align::Start class="w-36">
                <DropdownMenuGroup>
                    <DropdownMenuItem>
                        <Icon icon=lucide::SETTINGS_ICON decorative=false attr:aria-hidden="true" />
                        "Settings"
                    </DropdownMenuItem>
                    <DropdownMenuItem>
                        <Icon icon=lucide::SHARE2_ICON decorative=false attr:aria-hidden="true" />
                        "Share"
                    </DropdownMenuItem>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem variant=MenuItemVariant::Destructive>
                        <Icon icon=lucide::TRASH_ICON decorative=false attr:aria-hidden="true" />
                        "Remove"
                    </DropdownMenuItem>
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

#[component]
pub fn CDropdownMenu17() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Icon).attr("aria-label", "Notifications")>
                <Icon icon=lucide::BELL_ICON decorative=false attr:aria-hidden="true" />
            </DropdownMenuTrigger>
            <DropdownMenuContent align=Align::Start class="w-56">
                <DropdownMenuGroup>
                    <DropdownMenuLabel>"Notifications"</DropdownMenuLabel>
                    <DropdownMenuItem>
                        <span class="flex-1">"New message from Alex"</span>
                        <Icon icon=lucide::CHECK_ICON decorative=false attr:aria-hidden="true" />
                    </DropdownMenuItem>
                    <DropdownMenuItem>
                        <span class="flex-1">"Document approved"</span>
                    </DropdownMenuItem>
                    <DropdownMenuItem>
                        <span class="flex-1">"Pipeline stage updated"</span>
                    </DropdownMenuItem>
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
