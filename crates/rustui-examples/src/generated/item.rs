// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/item (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CItem1() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-md flex-col gap-2">
            <Item>
                <ItemContent>
                    <ItemTitle>"Default Item"</ItemTitle>
                    <ItemDescription>"A simple item with title and description."</ItemDescription>
                </ItemContent>
            </Item>
            <Item variant=ItemVariant::Outline>
                <ItemContent>
                    <ItemTitle>"Outline Item"</ItemTitle>
                    <ItemDescription>"An outlined item with visible border."</ItemDescription>
                </ItemContent>
            </Item>
            <Item variant=ItemVariant::Muted>
                <ItemContent>
                    <ItemTitle>"Muted Item"</ItemTitle>
                    <ItemDescription>"A muted item with subtle background."</ItemDescription>
                </ItemContent>
            </Item>
        </div>
    }
}

#[component]
pub fn CItem2() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-md flex-col gap-2">
            <Item variant=ItemVariant::Outline>
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <Icon icon=lucide::MAIL_ICON />
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Email Notifications"</ItemTitle>
                    <ItemDescription>"Receive updates via email"</ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Configure"</Button>
                </ItemActions>
            </Item>
            <Item variant=ItemVariant::Outline>
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <Icon icon=lucide::BELL_ICON />
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Push Notifications"</ItemTitle>
                    <ItemDescription>"Get notified on your device"</ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Button size=ButtonSize::Sm>"Enable"</Button>
                </ItemActions>
            </Item>
        </div>
    }
}

#[component]
pub fn CItem3() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-md flex-col gap-2">
            <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                <ItemMedia>
                    <Avatar>
                        <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                        <AvatarFallback>"AJ"</AvatarFallback>
                    </Avatar>
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Alex Johnson"</ItemTitle>
                    <ItemDescription>"Senior Software Engineer"</ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Follow"</Button>
                </ItemActions>
            </Item>
            <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                <ItemMedia>
                    <Avatar>
                        <AvatarImage src="https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                        <AvatarFallback>"SC"</AvatarFallback>
                    </Avatar>
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Sarah Chen"</ItemTitle>
                    <ItemDescription>"Product Designer"</ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Button size=ButtonSize::Sm>"Following"</Button>
                </ItemActions>
            </Item>
        </div>
    }
}

#[component]
pub fn CItem4() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-md flex-col">
            <ItemGroup class="gap-0">
                <Item render=As::a().attr("href", "#") size=ItemSize::Xs>
                    <ItemMedia variant=ItemMediaVariant::Icon>
                        <Icon icon=lucide::USER_ICON />
                    </ItemMedia>
                    <ItemContent>
                        <ItemTitle>"Profile"</ItemTitle>
                        <ItemDescription>"Manage your account details"</ItemDescription>
                    </ItemContent>
                    <ItemActions>
                        <Icon icon=lucide::CHEVRON_RIGHT_ICON class="text-muted-foreground size-4" />
                    </ItemActions>
                </Item>
                <ItemSeparator />
                <Item render=As::a().attr("href", "#") size=ItemSize::Xs>
                    <ItemMedia variant=ItemMediaVariant::Icon>
                        <Icon icon=lucide::SHIELD_ICON />
                    </ItemMedia>
                    <ItemContent>
                        <ItemTitle>"Security"</ItemTitle>
                        <ItemDescription>"Password and two-factor auth"</ItemDescription>
                    </ItemContent>
                    <ItemActions>
                        <Icon icon=lucide::CHEVRON_RIGHT_ICON class="text-muted-foreground size-4" />
                    </ItemActions>
                </Item>
                <ItemSeparator />
                <Item render=As::a().attr("href", "#") size=ItemSize::Xs>
                    <ItemMedia variant=ItemMediaVariant::Icon>
                        <Icon icon=lucide::CREDIT_CARD_ICON />
                    </ItemMedia>
                    <ItemContent>
                        <ItemTitle>"Billing"</ItemTitle>
                        <ItemDescription>"Plans, invoices, and payment"</ItemDescription>
                    </ItemContent>
                    <ItemActions>
                        <Icon icon=lucide::CHEVRON_RIGHT_ICON class="text-muted-foreground size-4" />
                    </ItemActions>
                </Item>
            </ItemGroup>
        </div>
    }
}

#[component]
pub fn CItem5() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-md flex-col">
            <ItemGroup>
                <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                    <ItemMedia>
                        <Avatar>
                            <AvatarImage src="https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                            <AvatarFallback>"SC"</AvatarFallback>
                        </Avatar>
                    </ItemMedia>
                    <ItemContent>
                        <ItemTitle>"Sarah Chen"</ItemTitle>
                        <ItemDescription>"Team Lead"</ItemDescription>
                    </ItemContent>
                    <ItemActions>
                        <Badge variant=BadgeVariant::Success size=BadgeSize::Sm>"Online"</Badge>
                    </ItemActions>
                </Item>
                <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                    <ItemMedia>
                        <Avatar>
                            <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                            <AvatarFallback>"AJ"</AvatarFallback>
                        </Avatar>
                    </ItemMedia>
                    <ItemContent>
                        <ItemTitle>"Alex Johnson"</ItemTitle>
                        <ItemDescription>"Developer"</ItemDescription>
                    </ItemContent>
                    <ItemActions>
                        <Badge variant=BadgeVariant::Warning size=BadgeSize::Sm>"Away"</Badge>
                    </ItemActions>
                </Item>
                <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                    <ItemMedia>
                        <Avatar>
                            <AvatarImage src="https://images.unsplash.com/photo-1472099645785-5658abf4ff4e?w=96&h=96&dpr=2&q=80" alt="David Kim" />
                            <AvatarFallback>"DK"</AvatarFallback>
                        </Avatar>
                    </ItemMedia>
                    <ItemContent>
                        <ItemTitle>"David Kim"</ItemTitle>
                        <ItemDescription>"Designer"</ItemDescription>
                    </ItemContent>
                    <ItemActions>
                        <Badge variant=BadgeVariant::Outline size=BadgeSize::Sm>"Offline"</Badge>
                    </ItemActions>
                </Item>
            </ItemGroup>
        </div>
    }
}

#[component]
pub fn CItem6() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-md flex-col gap-2">
            <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <Icon icon=lucide::FILE_TEXT_ICON />
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Quarterly Report.pdf"</ItemTitle>
                    <ItemDescription>"2.4 MB · Updated 2 hours ago"</ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm>"Final"</Badge>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm class="ml-2">"Open"</Button>
                </ItemActions>
            </Item>
            <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <Icon icon=lucide::FILE_SPREADSHEET_ICON />
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Budget 2025.xlsx"</ItemTitle>
                    <ItemDescription>"856 KB · Updated yesterday"</ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Badge variant=BadgeVariant::WarningLight size=BadgeSize::Sm>"Draft"</Badge>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm class="ml-2">"Open"</Button>
                </ItemActions>
            </Item>
            <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <Icon icon=lucide::IMAGE_ICON />
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Hero Banner.png"</ItemTitle>
                    <ItemDescription>"4.1 MB · Updated 3 days ago"</ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Badge variant=BadgeVariant::InfoLight size=BadgeSize::Sm>"Review"</Badge>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm class="ml-2">"Open"</Button>
                </ItemActions>
            </Item>
        </div>
    }
}

#[component]
pub fn CItem7() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-64 flex-col gap-0.5">
            <Item render=As::a().attr("href", "#") size=ItemSize::Xs>
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <Icon icon=lucide::SEARCH_ICON />
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Search"</ItemTitle>
                </ItemContent>
                <ItemActions>
                    <Kbd>"⌘K"</Kbd>
                </ItemActions>
            </Item>
            <Item render=As::a().attr("href", "#") size=ItemSize::Xs>
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <Icon icon=lucide::PLUS_ICON />
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"New File"</ItemTitle>
                </ItemContent>
                <ItemActions>
                    <Kbd>"⌘N"</Kbd>
                </ItemActions>
            </Item>
            <Item render=As::a().attr("href", "#") size=ItemSize::Xs>
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <Icon icon=lucide::SAVE_ICON />
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Save"</ItemTitle>
                </ItemContent>
                <ItemActions>
                    <Kbd>"⌘S"</Kbd>
                </ItemActions>
            </Item>
            <Item render=As::a().attr("href", "#") size=ItemSize::Xs>
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <Icon icon=lucide::SETTINGS_ICON />
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Settings"</ItemTitle>
                </ItemContent>
                <ItemActions>
                    <Kbd>"⌘,"</Kbd>
                </ItemActions>
            </Item>
            <Item render=As::a().attr("href", "#") size=ItemSize::Xs>
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <Icon icon=lucide::LOG_OUT_ICON />
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Sign Out"</ItemTitle>
                </ItemContent>
                <ItemActions>
                    <Kbd>"⌘Q"</Kbd>
                </ItemActions>
            </Item>
        </div>
    }
}

#[component]
pub fn CItem8() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-64 flex-col gap-0.5">
            <Item size=ItemSize::Xs render=As::a().attr("href", "#")>
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <Icon icon=lucide::INBOX_ICON />
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Inbox"</ItemTitle>
                </ItemContent>
                <ItemActions>
                    <Badge variant=BadgeVariant::SuccessLight class="rounded-full" size=BadgeSize::Xs>
                        "12"
                    </Badge>
                </ItemActions>
            </Item>
            <Item size=ItemSize::Xs render=As::a().attr("href", "#")>
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <Icon icon=lucide::SEND_ICON />
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Sent"</ItemTitle>
                </ItemContent>
            </Item>
            <Item size=ItemSize::Xs render=As::a().attr("href", "#")>
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <Icon icon=lucide::FILE_ICON />
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Drafts"</ItemTitle>
                </ItemContent>
                <ItemActions>
                    <Badge variant=BadgeVariant::SuccessLight class="rounded-full" size=BadgeSize::Xs>
                        "3"
                    </Badge>
                </ItemActions>
            </Item>
            <Item size=ItemSize::Xs render=As::a().attr("href", "#")>
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <Icon icon=lucide::ARCHIVE_ICON />
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Archive"</ItemTitle>
                </ItemContent>
            </Item>
            <Item size=ItemSize::Xs render=As::a().attr("href", "#")>
                <ItemMedia variant=ItemMediaVariant::Icon>
                    <Icon icon=lucide::TRASH2_ICON />
                </ItemMedia>
                <ItemContent>
                    <ItemTitle>"Trash"</ItemTitle>
                </ItemContent>
            </Item>
        </div>
    }
}

#[component]
pub fn CItem9() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-md flex-col">
            <ItemGroup>
                <div>
                    <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                        <ItemMedia>
                            <Avatar>
                                <AvatarImage src="https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                <AvatarFallback>"SC"</AvatarFallback>
                            </Avatar>
                        </ItemMedia>
                        <ItemContent>
                            <ItemTitle>"Sarah Chen"</ItemTitle>
                            <ItemDescription>"sarah@example.com"</ItemDescription>
                        </ItemContent>
                        <ItemActions>
                            <Badge variant=BadgeVariant::Default size=BadgeSize::Sm>"Admin"</Badge>
                            <DropdownMenu>
                                <DropdownMenuTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Icon).with_class("ml-1 size-7")>
                                    <Icon icon=lucide::MORE_HORIZONTAL_ICON />
                                    <span class="sr-only">"Actions"</span>
                                </DropdownMenuTrigger>
                                <DropdownMenuContent align=Align::End>
                                    <DropdownMenuItem>"Change Role"</DropdownMenuItem>
                                    <DropdownMenuItem>"View Profile"</DropdownMenuItem>
                                    <DropdownMenuSeparator />
                                    <DropdownMenuItem variant=MenuItemVariant::Destructive>
                                        "Remove"
                                    </DropdownMenuItem>
                                </DropdownMenuContent>
                            </DropdownMenu>
                        </ItemActions>
                    </Item>
                </div>
                <div>
                    <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                        <ItemMedia>
                            <Avatar>
                                <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                                <AvatarFallback>"AJ"</AvatarFallback>
                            </Avatar>
                        </ItemMedia>
                        <ItemContent>
                            <ItemTitle>"Alex Johnson"</ItemTitle>
                            <ItemDescription>"alex@example.com"</ItemDescription>
                        </ItemContent>
                        <ItemActions>
                            <Badge variant=BadgeVariant::InfoLight size=BadgeSize::Sm>"Editor"</Badge>
                            <DropdownMenu>
                                <DropdownMenuTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Icon).with_class("ml-1 size-7")>
                                    <Icon icon=lucide::MORE_HORIZONTAL_ICON />
                                    <span class="sr-only">"Actions"</span>
                                </DropdownMenuTrigger>
                                <DropdownMenuContent align=Align::End>
                                    <DropdownMenuItem>"Change Role"</DropdownMenuItem>
                                    <DropdownMenuItem>"View Profile"</DropdownMenuItem>
                                    <DropdownMenuSeparator />
                                    <DropdownMenuItem variant=MenuItemVariant::Destructive>
                                        "Remove"
                                    </DropdownMenuItem>
                                </DropdownMenuContent>
                            </DropdownMenu>
                        </ItemActions>
                    </Item>
                </div>
                <div>
                    <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                        <ItemMedia>
                            <Avatar>
                                <AvatarImage src="https://images.unsplash.com/photo-1438761681033-6461ffad8d80?w=96&h=96&dpr=2&q=80" alt="Emily Park" />
                                <AvatarFallback>"EP"</AvatarFallback>
                            </Avatar>
                        </ItemMedia>
                        <ItemContent>
                            <ItemTitle>"Emily Park"</ItemTitle>
                            <ItemDescription>"emily@example.com"</ItemDescription>
                        </ItemContent>
                        <ItemActions>
                            <Badge variant=BadgeVariant::Outline size=BadgeSize::Sm>"Viewer"</Badge>
                            <DropdownMenu>
                                <DropdownMenuTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Icon).with_class("ml-1 size-7")>
                                    <Icon icon=lucide::MORE_HORIZONTAL_ICON />
                                    <span class="sr-only">"Actions"</span>
                                </DropdownMenuTrigger>
                                <DropdownMenuContent align=Align::End>
                                    <DropdownMenuItem>"Change Role"</DropdownMenuItem>
                                    <DropdownMenuItem>"View Profile"</DropdownMenuItem>
                                    <DropdownMenuSeparator />
                                    <DropdownMenuItem variant=MenuItemVariant::Destructive>
                                        "Remove"
                                    </DropdownMenuItem>
                                </DropdownMenuContent>
                            </DropdownMenu>
                        </ItemActions>
                    </Item>
                </div>
            </ItemGroup>
        </div>
    }
}

#[component]
pub fn CItem10() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-xs flex-col gap-3">
            <Item variant=ItemVariant::Outline>
                <ItemHeader>
                    <div class="flex items-center gap-2">
                        <Icon icon=lucide::FOLDER_ICON decorative=false class="text-muted-foreground size-3.5" attr:aria-hidden="true" />
                        <span class="text-muted-foreground text-xs">"Project"</span>
                    </div>
                    <Badge variant=BadgeVariant::InfoLight size=BadgeSize::Xs>"In Progress"</Badge>
                </ItemHeader>
                <ItemContent>
                    <ItemTitle>"Website Redesign"</ItemTitle>
                    <ItemDescription>
                        "Complete overhaul of the marketing site with a focus on conversion optimization and modern design patterns."
                    </ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Open"</Button>
                </ItemActions>
                <ItemFooter>
                    <AvatarGroup>
                        <Avatar size=AvatarSize::Sm>
                            <AvatarImage src="https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80" alt="SC" />
                            <AvatarFallback>"SC"</AvatarFallback>
                        </Avatar>
                        <Avatar size=AvatarSize::Sm>
                            <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="AJ" />
                            <AvatarFallback>"AJ"</AvatarFallback>
                        </Avatar>
                        <Avatar size=AvatarSize::Sm>
                            <AvatarImage src="https://images.unsplash.com/photo-1438761681033-6461ffad8d80?w=96&h=96&dpr=2&q=80" alt="EP" />
                            <AvatarFallback>"EP"</AvatarFallback>
                        </Avatar>
                    </AvatarGroup>
                    <div class="flex items-center gap-2">
                        <Progress value=65.0 class="w-20" />
                        <span class="text-muted-foreground text-xs">"65%"</span>
                    </div>
                </ItemFooter>
            </Item>
        </div>
    }
}

#[component]
pub fn CItem11() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-md flex-col">
            <ItemGroup>
                <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                    <ItemMedia variant=ItemMediaVariant::Icon>
                        <Icon icon=lucide::DATABASE_ICON />
                    </ItemMedia>
                    <ItemContent>
                        <ItemTitle>"Database"</ItemTitle>
                        <ItemDescription>"Sync records from your data warehouse"</ItemDescription>
                    </ItemContent>
                    <ItemActions>
                        <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm>"Connected"</Badge>
                    </ItemActions>
                </Item>
                <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                    <ItemMedia variant=ItemMediaVariant::Icon>
                        <Icon icon=lucide::WEBHOOK_ICON />
                    </ItemMedia>
                    <ItemContent>
                        <ItemTitle>"Webhooks"</ItemTitle>
                        <ItemDescription>"Push realtime events to your endpoints"</ItemDescription>
                    </ItemContent>
                    <ItemActions>
                        <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm>"Connected"</Badge>
                    </ItemActions>
                </Item>
                <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                    <ItemMedia variant=ItemMediaVariant::Icon>
                        <Icon icon=lucide::CODE_ICON />
                    </ItemMedia>
                    <ItemContent>
                        <ItemTitle>"API access"</ItemTitle>
                        <ItemDescription>"Build custom integrations with the REST API"</ItemDescription>
                    </ItemContent>
                    <ItemActions>
                        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Connect"</Button>
                    </ItemActions>
                </Item>
            </ItemGroup>
        </div>
    }
}

#[component]
pub fn CItem12() -> impl IntoView {
    view! {
        <div class="mx-auto flex w-full max-w-md flex-col">
            <ItemGroup>
                <div>
                    <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                        <ItemMedia>
                            <Avatar size=AvatarSize::Sm>
                                <AvatarImage src="https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                <AvatarFallback>"SC"</AvatarFallback>
                            </Avatar>
                        </ItemMedia>
                        <ItemContent>
                            <ItemTitle>"Sarah Chen"</ItemTitle>
                            <ItemDescription>
                                <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Xs class="mr-1 align-text-top">
                                    "deployed"
                                </Badge>
                                "v2.4.1 to production"
                            </ItemDescription>
                        </ItemContent>
                        <ItemActions>
                            <span class="text-muted-foreground text-xs whitespace-nowrap">"5 min ago"</span>
                        </ItemActions>
                    </Item>
                </div>
                <div>
                    <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                        <ItemMedia>
                            <Avatar size=AvatarSize::Sm>
                                <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Marcus Johnson" />
                                <AvatarFallback>"MJ"</AvatarFallback>
                            </Avatar>
                        </ItemMedia>
                        <ItemContent>
                            <ItemTitle>"Marcus Johnson"</ItemTitle>
                            <ItemDescription>
                                <Badge variant=BadgeVariant::InfoLight size=BadgeSize::Xs class="mr-1 align-text-top">
                                    "merged"
                                </Badge>
                                "feat/dark-mode into main"
                            </ItemDescription>
                        </ItemContent>
                        <ItemActions>
                            <span class="text-muted-foreground text-xs whitespace-nowrap">"32 min ago"</span>
                        </ItemActions>
                    </Item>
                </div>
                <div>
                    <Item variant=ItemVariant::Outline size=ItemSize::Xs>
                        <ItemMedia>
                            <Avatar size=AvatarSize::Sm>
                                <AvatarImage src="https://images.unsplash.com/photo-1438761681033-6461ffad8d80?w=96&h=96&dpr=2&q=80" alt="Emily Park" />
                                <AvatarFallback>"EP"</AvatarFallback>
                            </Avatar>
                        </ItemMedia>
                        <ItemContent>
                            <ItemTitle>"Emily Park"</ItemTitle>
                            <ItemDescription>
                                <Badge variant=BadgeVariant::WarningLight size=BadgeSize::Xs class="mr-1 align-text-top">
                                    "opened"
                                </Badge>
                                "issue #284: Fix mobile nav"
                            </ItemDescription>
                        </ItemContent>
                        <ItemActions>
                            <span class="text-muted-foreground text-xs whitespace-nowrap">"1 hour ago"</span>
                        </ItemActions>
                    </Item>
                </div>
            </ItemGroup>
        </div>
    }
}
