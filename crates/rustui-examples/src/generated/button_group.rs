// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/button-group (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup1() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline>"Button"</Button>
            <Button variant=ButtonVariant::Outline>"Another Button"</Button>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup2() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline>"Button"</Button>
            <Input attr:placeholder="Type something here..." />
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup3() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline>
                <Icon icon=lucide::FILE_TEXT_ICON decorative=false attr:aria-hidden="true" />
                <Badge variant=BadgeVariant::WarningLight>"Draft"</Badge>
            </Button>
            <Button variant=ButtonVariant::Outline>
                <Icon icon=lucide::PENCIL_ICON decorative=false attr:aria-hidden="true" />
                <span>"Edit"</span>
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>
                <Icon icon=lucide::UPLOAD_ICON decorative=false attr:aria-hidden="true" />
            </Button>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup4() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline>"Update"</Button>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon)>
                    <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="w-36">
                    <DropdownMenuItem>"Production"</DropdownMenuItem>
                    <DropdownMenuItem>"Staging"</DropdownMenuItem>
                    <DropdownMenuItem>"Development"</DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup5() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline>
                <Icon icon=lucide::USERS_ICON decorative=false attr:aria-hidden="true" />
                <span>"Team"</span>
            </Button>
            <ButtonGroupText class="gap-0 bg-transparent">
                <AvatarGroup>
                    <Avatar class="size-5">
                        <AvatarImage src="https://github.com/shadcn.png" alt="Shadcn" />
                        <AvatarFallback>"CN"</AvatarFallback>
                    </Avatar>
                    <Avatar class="size-5">
                        <AvatarImage src="https://github.com/maxleiter.png" alt="Max" />
                        <AvatarFallback>"ML"</AvatarFallback>
                    </Avatar>
                    <Avatar class="size-5">
                        <AvatarImage src="https://github.com/evilrabbit.png" alt="Evil Rabbit" />
                        <AvatarFallback>"ER"</AvatarFallback>
                    </Avatar>
                </AvatarGroup>
                <div class="ml-2 flex items-center gap-1">
                    <span class="size-1.5 rounded-full bg-green-500" />
                    <span class="text-muted-foreground text-xs font-medium">"3 Live"</span>
                </div>
            </ButtonGroupText>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>
                <Icon icon=lucide::PLUS_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>
                <Icon icon=lucide::CLOCK_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon)>
                    <Icon icon=lucide::MORE_HORIZONTAL_ICON decorative=false attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="w-48">
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"Team Settings"</DropdownMenuLabel>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem>
                            <Icon icon=lucide::USER_ICON decorative=false attr:aria-hidden="true" />
                            <span>"Manage members"</span>
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::SETTINGS_ICON decorative=false attr:aria-hidden="true" />
                            <span>"Team preferences"</span>
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem>
                        <Icon icon=lucide::EXTERNAL_LINK_ICON decorative=false attr:aria-hidden="true" />
                        <span>"Open dashboard"</span>
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup6() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>
                <Icon icon=lucide::FLIP_HORIZONTAL_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>
                <Icon icon=lucide::FLIP_VERTICAL_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>
                <Icon icon=lucide::ROTATE_CW_ICON decorative=false attr:aria-hidden="true" />
            </Button>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup7() -> impl IntoView {
    view! {
        <ButtonGroup>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("gap-2")>
                    <Icon icon=lucide::GIT_MERGE_ICON decorative=false attr:aria-hidden="true" />
                    <span>"main"</span>
                    <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false attr:aria-hidden="true" class="size-3.5 opacity-60" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::Start class="w-48">
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"Switch Branch"</DropdownMenuLabel>
                        <DropdownMenuItem>
                            <Icon icon=lucide::GIT_BRANCH_ICON decorative=false attr:aria-hidden="true" />
                            <span>"main"</span>
                            <Icon icon=lucide::CHECK_ICON decorative=false attr:aria-hidden="true" class="text-primary ml-auto size-3.5" />
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::GIT_BRANCH_ICON decorative=false attr:aria-hidden="true" />
                            <span>"develop"</span>
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::GIT_BRANCH_ICON decorative=false attr:aria-hidden="true" />
                            <span>"feature/auth"</span>
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
            <ButtonGroupText class="bg-transparent">
                <div class="size-1.5 animate-pulse rounded-full bg-green-600" />
                <span>"Production"</span>
            </ButtonGroupText>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>
                <Icon icon=lucide::REFRESH_CW_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>
                <Icon icon=lucide::EXTERNAL_LINK_ICON decorative=false attr:aria-hidden="true" />
            </Button>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup8() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline>
                <Icon icon=lucide::HEART_ICON decorative=false attr:aria-hidden="true" />
                "Like"
            </Button>
            <Button variant=ButtonVariant::Outline class="w-12" render=As::span()>"1.2K"</Button>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup9() -> impl IntoView {
    view! {
        <ButtonGroup>
            <ButtonGroup>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>
                    <Icon icon=lucide::SEND_ICON decorative=false attr:aria-hidden="true" />
                </Button>
            </ButtonGroup>
            <ButtonGroup>
                <InputGroup>
                    <InputGroupInput attr:placeholder="Send a message..." />
                    <Tooltip>
                        <TooltipTrigger render=input_group_addon_as(InputGroupAddonAlign::InlineEnd)>
                            <Icon icon=lucide::AUDIO_LINES_ICON decorative=false attr:aria-hidden="true" />
                        </TooltipTrigger>
                        <TooltipContent>"Voice Mode"</TooltipContent>
                    </Tooltip>
                </InputGroup>
            </ButtonGroup>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup10() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>
                <Icon icon=lucide::ARROW_LEFT_ICON decorative=false attr:aria-hidden="true" />
                "Previous"
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"1"</Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"2"</Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"3"</Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>
                "Next"
                <Icon icon=lucide::ARROW_RIGHT_ICON decorative=false attr:aria-hidden="true" />
            </Button>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup11() -> impl IntoView {
    view! {
        <ButtonGroup>
            <ButtonGroup>
                <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm>
                    <Icon icon=lucide::ARROW_LEFT_ICON decorative=false attr:aria-hidden="true" />
                </Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"1"</Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"2"</Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"3"</Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm>
                    <Icon icon=lucide::ARROW_RIGHT_ICON decorative=false attr:aria-hidden="true" />
                </Button>
            </ButtonGroup>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup12() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm attr:aria-label="Align left">
                <Icon icon=lucide::ALIGN_LEFT_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm attr:aria-label="Align center">
                <Icon icon=lucide::ALIGN_CENTER_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm attr:aria-label="Align right">
                <Icon icon=lucide::ALIGN_RIGHT_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm attr:aria-label="Align justify">
                <Icon icon=lucide::MENU_ICON decorative=false attr:aria-hidden="true" />
            </Button>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup13() -> impl IntoView {
    view! {
        <ButtonGroup orientation=ButtonGroupOrientation::Vertical>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Add">
                <Icon icon=lucide::PLUS_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Subtract">
                <Icon icon=lucide::MINUS_ICON decorative=false attr:aria-hidden="true" />
            </Button>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup14() -> impl IntoView {
    view! {
        <ButtonGroup orientation=ButtonGroupOrientation::Vertical>
            <ButtonGroup orientation=ButtonGroupOrientation::Vertical>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Search">
                    <Icon icon=lucide::SEARCH_ICON decorative=false attr:aria-hidden="true" />
                </Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Copy">
                    <Icon icon=lucide::COPY_ICON decorative=false attr:aria-hidden="true" />
                </Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Share">
                    <Icon icon=lucide::UPLOAD_ICON decorative=false attr:aria-hidden="true" />
                </Button>
            </ButtonGroup>
            <ButtonGroup>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Trash">
                    <Icon icon=lucide::TRASH2_ICON decorative=false attr:aria-hidden="true" />
                </Button>
            </ButtonGroup>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup15() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline>
                <Icon icon=lucide::STAR_ICON decorative=false attr:aria-hidden="true" />
                <span>"Star"</span>
                <Badge variant=BadgeVariant::Secondary>"2.4k"</Badge>
            </Button>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon)>
                    <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false attr:aria-hidden="true" />
                    <span class="sr-only">"Toggle dropdown"</span>
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="min-w-40">
                    <DropdownMenuItem>
                        <Icon icon=lucide::EYE_ICON decorative=false attr:aria-hidden="true" />
                        "Watch"
                    </DropdownMenuItem>
                    <DropdownMenuItem>
                        <Icon icon=lucide::GIT_FORK_ICON decorative=false attr:aria-hidden="true" />
                        "Fork"
                    </DropdownMenuItem>
                    <DropdownMenuItem>
                        <Icon icon=lucide::LIST_PLUS_ICON decorative=false attr:aria-hidden="true" />
                        "Add to list"
                    </DropdownMenuItem>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem>
                        <Icon icon=lucide::SHARE2_ICON decorative=false attr:aria-hidden="true" />
                        "Share"
                    </DropdownMenuItem>
                    <DropdownMenuItem>
                        <Icon icon=lucide::BELL_ICON decorative=false attr:aria-hidden="true" />
                        "Notifications"
                    </DropdownMenuItem>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem>
                        <Icon icon=lucide::FLAG_ICON decorative=false attr:aria-hidden="true" />
                        "Report"
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup16() -> impl IntoView {
    view! {
        <ButtonGroup class="max-w-xs">
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).attr("aria-label", "Filter")>
                    <Icon icon=lucide::LIST_FILTER_ICON decorative=false attr:aria-hidden="true" />
                    "Filter"
                    <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::Start class="w-40">
                    <DropdownMenuItem>"All Records"</DropdownMenuItem>
                    <DropdownMenuItem>"Recent"</DropdownMenuItem>
                    <DropdownMenuItem>"Archived"</DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
            <Input attr:placeholder="Filter records..." />
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>
                <Icon icon=lucide::XICON decorative=false attr:aria-hidden="true" />
            </Button>
        </ButtonGroup>
    }
}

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

#[component]
pub fn CButtonGroup18() -> impl IntoView {
    view! {
        <ButtonGroup class="**:data-[slot=button]:border-r-0">
            <Button>
                <Icon icon=lucide::PLAY_ICON decorative=false attr:aria-hidden="true" class="fill-current" />
                <span>"Execute"</span>
            </Button>
            <ButtonGroupSeparator class="bg-primary/72" />
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Default, ButtonSize::Icon).with_class("border-primary-foreground/20 rounded-l-none border-l")>
                    <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="w-40">
                    <DropdownMenuItem>"Commit & Push"</DropdownMenuItem>
                    <DropdownMenuItem>"Commit & Sync"</DropdownMenuItem>
                    <DropdownMenuItem>"Amend Last Commit"</DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup19() -> impl IntoView {
    view! {
        <ButtonGroup class="max-w-xs">
            <InputGroup>
                <InputGroupAddon>
                    <Icon icon=lucide::SEARCH_ICON decorative=false attr:aria-hidden="true" />
                </InputGroupAddon>
                <InputGroupInput attr:placeholder="Filter records..." />
            </InputGroup>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon).attr("aria-label", "Filter")>
                    <Icon icon=lucide::ELLIPSIS_VERTICAL_ICON decorative=false attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="w-40">
                    <DropdownMenuItem>"All Records"</DropdownMenuItem>
                    <DropdownMenuItem>"Recent"</DropdownMenuItem>
                    <DropdownMenuItem>"Archived"</DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup20() -> impl IntoView {
    view! {
        <ButtonGroup class="max-w-xs">
            <InputGroup>
                <InputGroupAddon>
                    <Icon icon=lucide::SEARCH_ICON decorative=false attr:aria-hidden="true" />
                </InputGroupAddon>
                <InputGroupInput attr:placeholder="Filter records..." />
            </InputGroup>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Default, ButtonSize::Default).attr("aria-label", "Search").with_class("border-primary border")>
                    "Search"
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="w-40">
                    <DropdownMenuItem>"All Records"</DropdownMenuItem>
                    <DropdownMenuItem>"Recent"</DropdownMenuItem>
                    <DropdownMenuItem>"Archived"</DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup21() -> impl IntoView {
    view! {
        <ButtonGroup class="max-w-xs">
            <InputGroup>
                <InputGroupAddon>
                    <Icon icon=lucide::FILE_ICON decorative=false attr:aria-hidden="true" />
                </InputGroupAddon>
                <InputGroupInput attr:placeholder="Enter file name..." />
            </InputGroup>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon).attr("aria-label", "Filter")>
                    <Icon icon=lucide::PLUS_ICON decorative=false attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="w-40">
                    <DropdownMenuItem>"New File"</DropdownMenuItem>
                    <DropdownMenuItem>"New Folder"</DropdownMenuItem>
                    <DropdownMenuItem>"New Workspace"</DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup22() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline attr:aria-label="Files">
                <Icon icon=lucide::FILE_ICON decorative=false attr:aria-hidden="true" />
                "Files"
            </Button>
            <Button variant=ButtonVariant::Outline disabled=true attr:aria-label="Folder">
                <Icon icon=lucide::FOLDER_ICON decorative=false attr:aria-hidden="true" />
                "Folder"
            </Button>
            <Button variant=ButtonVariant::Outline attr:aria-label="Trash">
                <Icon icon=lucide::TRASH_ICON decorative=false attr:aria-hidden="true" />
                "Trash"
            </Button>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup23() -> impl IntoView {
    view! {
        <ButtonGroup class="**:data-[slot=button]:border-0">
            <Button attr:aria-label="Files">
                <Icon icon=lucide::FILE_ICON decorative=false attr:aria-hidden="true" />
                "Files"
            </Button>
            <ButtonGroupSeparator class="bg-primary/72" />
            <Button attr:aria-label="Folder">
                <Icon icon=lucide::FOLDER_ICON decorative=false attr:aria-hidden="true" />
                "Folder"
            </Button>
            <ButtonGroupSeparator class="bg-primary/72" />
            <Button attr:aria-label="Trash">
                <Icon icon=lucide::IMAGE_ICON decorative=false attr:aria-hidden="true" />
                "Media"
            </Button>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup24() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Grid view">
                <Icon icon=lucide::LAYOUT_GRID_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="List view">
                <Icon icon=lucide::LIST_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Table view">
                <Icon icon=lucide::TABLE_ICON decorative=false attr:aria-hidden="true" />
            </Button>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup25() -> impl IntoView {
    let rating = RwSignal::new(None::<i32>);
    view! {
        <div class="space-y-3">
            <p class="text-sm font-medium">"How likely are you to recommend us?"</p>
            <ButtonGroup>
                <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm on:click=move |_| rating.set(Some(1)) class=Signal::derive(move || cn!(if rating.get() == Some(1) { "bg-primary hover:bg-primary hover:text-primary-foreground hover:border-primary text-primary-foreground border-primary" } else { "" }))>
                    "1"
                </Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm on:click=move |_| rating.set(Some(2)) class=Signal::derive(move || cn!(if rating.get() == Some(2) { "bg-primary hover:bg-primary hover:text-primary-foreground hover:border-primary text-primary-foreground border-primary" } else { "" }))>
                    "2"
                </Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm on:click=move |_| rating.set(Some(3)) class=Signal::derive(move || cn!(if rating.get() == Some(3) { "bg-primary hover:bg-primary hover:text-primary-foreground hover:border-primary text-primary-foreground border-primary" } else { "" }))>
                    "3"
                </Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm on:click=move |_| rating.set(Some(4)) class=Signal::derive(move || cn!(if rating.get() == Some(4) { "bg-primary hover:bg-primary hover:text-primary-foreground hover:border-primary text-primary-foreground border-primary" } else { "" }))>
                    "4"
                </Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm on:click=move |_| rating.set(Some(5)) class=Signal::derive(move || cn!(if rating.get() == Some(5) { "bg-primary hover:bg-primary hover:text-primary-foreground hover:border-primary text-primary-foreground border-primary" } else { "" }))>
                    "5"
                </Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm on:click=move |_| rating.set(Some(6)) class=Signal::derive(move || cn!(if rating.get() == Some(6) { "bg-primary hover:bg-primary hover:text-primary-foreground hover:border-primary text-primary-foreground border-primary" } else { "" }))>
                    "6"
                </Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm on:click=move |_| rating.set(Some(7)) class=Signal::derive(move || cn!(if rating.get() == Some(7) { "bg-primary hover:bg-primary hover:text-primary-foreground hover:border-primary text-primary-foreground border-primary" } else { "" }))>
                    "7"
                </Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm on:click=move |_| rating.set(Some(8)) class=Signal::derive(move || cn!(if rating.get() == Some(8) { "bg-primary hover:bg-primary hover:text-primary-foreground hover:border-primary text-primary-foreground border-primary" } else { "" }))>
                    "8"
                </Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm on:click=move |_| rating.set(Some(9)) class=Signal::derive(move || cn!(if rating.get() == Some(9) { "bg-primary hover:bg-primary hover:text-primary-foreground hover:border-primary text-primary-foreground border-primary" } else { "" }))>
                    "9"
                </Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm on:click=move |_| rating.set(Some(10)) class=Signal::derive(move || cn!(if rating.get() == Some(10) { "bg-primary hover:bg-primary hover:text-primary-foreground hover:border-primary text-primary-foreground border-primary" } else { "" }))>
                    "10"
                </Button>
            </ButtonGroup>
            <div class="text-muted-foreground flex justify-between text-xs">
                <span>"Not likely"</span>
                <span>"Very likely"</span>
            </div>
        </div>
    }
}

#[component]
pub fn CButtonGroup26() -> impl IntoView {
    let selected_user = RwSignal::new(Some("3".to_string()));
    view! {
        <ButtonGroup>
            <Select value=Signal::derive(move || selected_user.get().unwrap_or_default()) on_value_change=move |next: String| selected_user.set(Some(next).filter(|v| !v.is_empty())) items=[("1", "Alex Johnson"), ("2", "Sarah Chen"), ("3", "Michael Rodriguez"), ("4", "Emma Wilson")]>
                <SelectTrigger class="w-40">
                    <SelectValue view=|chosen: Values| match chosen.first() {
                            "1" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                                        <AvatarFallback class="text-[10px]">"AJ"</AvatarFallback>
                                    </Avatar>
                                    <span class="truncate">"Alex Johnson"</span>
                                </span>
                            }.into_any(),
                            "2" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                        <AvatarFallback class="text-[10px]">"SC"</AvatarFallback>
                                    </Avatar>
                                    <span class="truncate">"Sarah Chen"</span>
                                </span>
                            }.into_any(),
                            "3" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                                        <AvatarFallback class="text-[10px]">"MR"</AvatarFallback>
                                    </Avatar>
                                    <span class="truncate">"Michael Rodriguez"</span>
                                </span>
                            }.into_any(),
                            "4" => view! {
                                <span class="flex items-center gap-2">
                                    <Avatar class="size-5">
                                        <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" />
                                        <AvatarFallback class="text-[10px]">"EW"</AvatarFallback>
                                    </Avatar>
                                    <span class="truncate">"Emma Wilson"</span>
                                </span>
                            }.into_any(),
                            _ => "".into_any(),
                        } />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false class="min-w-[200px]">
                    <SelectGroup>
                        <SelectLabel>"Team Members"</SelectLabel>
                        <SelectItem value="1">
                            <Avatar class="size-6">
                                <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                                <AvatarFallback class="text-[10px]">"AJ"</AvatarFallback>
                            </Avatar>
                            <span>"Alex Johnson"</span>
                        </SelectItem>
                        <SelectItem value="2">
                            <Avatar class="size-6">
                                <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                <AvatarFallback class="text-[10px]">"SC"</AvatarFallback>
                            </Avatar>
                            <span>"Sarah Chen"</span>
                        </SelectItem>
                        <SelectItem value="3">
                            <Avatar class="size-6">
                                <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                                <AvatarFallback class="text-[10px]">"MR"</AvatarFallback>
                            </Avatar>
                            <span>"Michael Rodriguez"</span>
                        </SelectItem>
                        <SelectItem value="4">
                            <Avatar class="size-6">
                                <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" />
                                <AvatarFallback class="text-[10px]">"EW"</AvatarFallback>
                            </Avatar>
                            <span>"Emma Wilson"</span>
                        </SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Add Tag">
                <Icon icon=lucide::PLUS_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Settings">
                <Icon icon=lucide::SETTINGS2_ICON decorative=false attr:aria-hidden="true" />
            </Button>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup27() -> impl IntoView {
    view! {
        <ButtonGroup class="max-w-xs">
            <Select default_value="2" items=[("1", "In Progress"), ("2", "Completed"), ("3", "Pending"), ("4", "Cancelled"), ("5", "Rejected")]>
                <SelectTrigger class="min-w-36">
                    <SelectValue view=|chosen: Values| match chosen.first() {
                            "1" => view! {
                                <span class="flex items-center gap-2">
                                    <span class=cn!("size-1.5 rounded-full", "bg-violet-500") />
                                    <span>"In Progress"</span>
                                </span>
                            }.into_any(),
                            "2" => view! {
                                <span class="flex items-center gap-2">
                                    <span class=cn!("size-1.5 rounded-full", "bg-green-500") />
                                    <span>"Completed"</span>
                                </span>
                            }.into_any(),
                            "3" => view! {
                                <span class="flex items-center gap-2">
                                    <span class=cn!("size-1.5 rounded-full", "bg-primary") />
                                    <span>"Pending"</span>
                                </span>
                            }.into_any(),
                            "4" => view! {
                                <span class="flex items-center gap-2">
                                    <span class=cn!("size-1.5 rounded-full", "bg-yellow-500") />
                                    <span>"Cancelled"</span>
                                </span>
                            }.into_any(),
                            "5" => view! {
                                <span class="flex items-center gap-2">
                                    <span class=cn!("size-1.5 rounded-full", "bg-destructive") />
                                    <span>"Rejected"</span>
                                </span>
                            }.into_any(),
                            _ => "".into_any(),
                        } />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem value="1">
                            <span class="flex items-center gap-2">
                                <span class=cn!("size-1.5 rounded-full", "bg-violet-500") />
                                <span>"In Progress"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="2">
                            <span class="flex items-center gap-2">
                                <span class=cn!("size-1.5 rounded-full", "bg-green-500") />
                                <span>"Completed"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="3">
                            <span class="flex items-center gap-2">
                                <span class=cn!("size-1.5 rounded-full", "bg-primary") />
                                <span>"Pending"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="4">
                            <span class="flex items-center gap-2">
                                <span class=cn!("size-1.5 rounded-full", "bg-yellow-500") />
                                <span>"Cancelled"</span>
                            </span>
                        </SelectItem>
                        <SelectItem value="5">
                            <span class="flex items-center gap-2">
                                <span class=cn!("size-1.5 rounded-full", "bg-destructive") />
                                <span>"Rejected"</span>
                            </span>
                        </SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
            <Input attr:placeholder="Search tasks..." />
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup29() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline>
                <Icon icon=lucide::USER_PLUS_ICON decorative=false attr:aria-hidden="true" />
                "Follow"
            </Button>
            <ButtonGroupText class="text-muted-foreground">"2.4k followers"</ButtonGroupText>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup30() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button size=ButtonSize::Sm variant=ButtonVariant::Default attr:aria-label="Following 2.4k" class="border-primary">
                <Icon icon=lucide::STAR_ICON />
                "Star"
            </Button>
            <ButtonGroupText class="border-primary">"2.4k"</ButtonGroupText>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup31() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button size=ButtonSize::Sm class="border-primary">
                <Icon icon=lucide::SHARE2_ICON />
                "Share"
            </Button>
            <ButtonGroupText class="text-muted-foreground bg-transparent px-2">"128 Shares"</ButtonGroupText>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup32() -> impl IntoView {
    let view = RwSignal::new("list".to_string());
    view! {
        <div class="flex items-center gap-2">
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon).attr("aria-label", "Sort")>
                    <Icon icon=lucide::LIST_FILTER_ICON />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::Start class="min-w-40">
                    <DropdownMenuItem>"Newest"</DropdownMenuItem>
                    <DropdownMenuItem>"Oldest"</DropdownMenuItem>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem>"Recently Updated"</DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
            <ButtonGroup>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Icon class=Signal::derive(move || cn!(if view.get() == "grid" { "bg-muted" } else { "" })) on:click=move |_| view.set("grid".to_string()) attr:aria-label="Grid view">
                    <Icon icon=lucide::LAYOUT_GRID_ICON decorative=false attr:aria-hidden="true" />
                </Button>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Icon class=Signal::derive(move || cn!(if view.get() == "list" { "bg-muted" } else { "" })) on:click=move |_| view.set("list".to_string()) attr:aria-label="List view">
                    <Icon icon=lucide::LIST_ICON decorative=false attr:aria-hidden="true" />
                </Button>
            </ButtonGroup>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Default, ButtonSize::Default)>
                    "Add New..."
                    <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false attr:aria-hidden="true" class="opacity-60" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="min-w-40">
                    <DropdownMenuItem>
                        <Icon icon=lucide::PLUS_ICON decorative=false attr:aria-hidden="true" />
                        "Project"
                    </DropdownMenuItem>
                    <DropdownMenuItem>
                        <Icon icon=lucide::PLUS_ICON decorative=false attr:aria-hidden="true" />
                        "Domain"
                    </DropdownMenuItem>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem>
                        <Icon icon=lucide::PLUS_ICON decorative=false attr:aria-hidden="true" />
                        "Team"
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}

#[component]
pub fn CButtonGroup33() -> impl IntoView {
    let env = RwSignal::new(Some("development".to_string()));
    let range = RwSignal::new(Some("12h".to_string()));
    view! {
        <ButtonGroup>
            <Select value=Signal::derive(move || env.get().unwrap_or_default()) on_value_change=move |next: String| env.set(Some(next).filter(|v| !v.is_empty())) items=[("production", "Production"), ("staging", "Staging"), ("development", "Development")]>
                <SelectTrigger class="w-40">
                    <SelectValue view=|chosen: Values| match chosen.first() {
                            "production" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::GLOBE_ICON decorative=false attr:aria-hidden="true" class="size-3.5 opacity-60" />
                                    <span>"Production"</span>
                                </span>
                            }.into_any(),
                            "staging" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::LAYERS_ICON decorative=false attr:aria-hidden="true" class="size-3.5 opacity-60" />
                                    <span>"Staging"</span>
                                </span>
                            }.into_any(),
                            "development" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::TERMINAL_ICON decorative=false attr:aria-hidden="true" class="size-3.5 opacity-60" />
                                    <span>"Development"</span>
                                </span>
                            }.into_any(),
                            _ => view! {
                                <span class="flex items-center gap-2">
                                    <span />
                                </span>
                            }.into_any(),
                        } />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false align=Align::Start>
                    <SelectGroup>
                        <SelectItem value="production">
                            <div class="flex items-center gap-2">
                                <Icon icon=lucide::GLOBE_ICON decorative=false attr:aria-hidden="true" class="size-3.5 opacity-60" />
                                <span>"Production"</span>
                            </div>
                        </SelectItem>
                        <SelectItem value="staging">
                            <div class="flex items-center gap-2">
                                <Icon icon=lucide::LAYERS_ICON decorative=false attr:aria-hidden="true" class="size-3.5 opacity-60" />
                                <span>"Staging"</span>
                            </div>
                        </SelectItem>
                        <SelectItem value="development">
                            <div class="flex items-center gap-2">
                                <Icon icon=lucide::TERMINAL_ICON decorative=false attr:aria-hidden="true" class="size-3.5 opacity-60" />
                                <span>"Development"</span>
                            </div>
                        </SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
            <Select value=Signal::derive(move || range.get().unwrap_or_default()) on_value_change=move |next: String| range.set(Some(next).filter(|v| !v.is_empty())) items=[("1h", "Last hour"), ("6h", "Last 6 hours"), ("12h", "Last 12 hours"), ("24h", "Last 24 hours"), ("3d", "Last 3 days"), ("7d", "Last 7 days"), ("14d", "Last 14 days"), ("30d", "Last 30 days")]>
                <SelectTrigger class="w-40">
                    <SelectValue view=|chosen: Values| match chosen.first() {
                            "1h" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::CLOCK_ICON class="size-3.5 opacity-60" />
                                    <span>"Last hour"</span>
                                </span>
                            }.into_any(),
                            "6h" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::CLOCK_ICON class="size-3.5 opacity-60" />
                                    <span>"Last 6 hours"</span>
                                </span>
                            }.into_any(),
                            "12h" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::CLOCK_ICON class="size-3.5 opacity-60" />
                                    <span>"Last 12 hours"</span>
                                </span>
                            }.into_any(),
                            "24h" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::CLOCK_ICON class="size-3.5 opacity-60" />
                                    <span>"Last 24 hours"</span>
                                </span>
                            }.into_any(),
                            "3d" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::CLOCK_ICON class="size-3.5 opacity-60" />
                                    <span>"Last 3 days"</span>
                                </span>
                            }.into_any(),
                            "7d" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::CLOCK_ICON class="size-3.5 opacity-60" />
                                    <span>"Last 7 days"</span>
                                </span>
                            }.into_any(),
                            "14d" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::CLOCK_ICON class="size-3.5 opacity-60" />
                                    <span>"Last 14 days"</span>
                                </span>
                            }.into_any(),
                            "30d" => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::CLOCK_ICON class="size-3.5 opacity-60" />
                                    <span>"Last 30 days"</span>
                                </span>
                            }.into_any(),
                            _ => view! {
                                <span class="flex items-center gap-2">
                                    <Icon icon=lucide::CLOCK_ICON class="size-3.5 opacity-60" />
                                    <span />
                                </span>
                            }.into_any(),
                        } />
                </SelectTrigger>
                <SelectContent align_item_with_trigger=false>
                    <SelectGroup>
                        <SelectItem value="1h">"Last hour"</SelectItem>
                        <SelectItem value="6h">"Last 6 hours"</SelectItem>
                        <SelectItem value="12h">"Last 12 hours"</SelectItem>
                        <SelectItem value="24h">"Last 24 hours"</SelectItem>
                    </SelectGroup>
                    <SelectSeparator />
                    <SelectGroup>
                        <SelectLabel>"Observability Plus"</SelectLabel>
                        <SelectItem value="3d">"Last 3 days"</SelectItem>
                        <SelectItem value="7d">"Last 7 days"</SelectItem>
                        <SelectItem value="14d">"Last 14 days"</SelectItem>
                        <SelectItem value="30d">"Last 30 days"</SelectItem>
                    </SelectGroup>
                </SelectContent>
            </Select>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup34() -> impl IntoView {
    let active = RwSignal::new("Paths".to_string());
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline class=Signal::derive(move || cn!(if active.get() == "Routes" { "bg-muted" } else { "" })) on:click=move |_| active.set("Routes".to_string())>
                <Icon icon=lucide::ROUTE_ICON decorative=false attr:aria-hidden="true" class="size-3.5 opacity-60" />
                "Routes"
            </Button>
            <Button variant=ButtonVariant::Outline class=Signal::derive(move || cn!(if active.get() == "Paths" { "bg-muted" } else { "" })) on:click=move |_| active.set("Paths".to_string())>
                <Icon icon=lucide::WAYPOINTS_ICON decorative=false attr:aria-hidden="true" class="size-3.5 opacity-60" />
                "Paths"
            </Button>
            <Button variant=ButtonVariant::Outline class=Signal::derive(move || cn!(if active.get() == "Bot Name" { "bg-muted" } else { "" })) on:click=move |_| active.set("Bot Name".to_string())>
                <Icon icon=lucide::BOT_ICON decorative=false attr:aria-hidden="true" class="size-3.5 opacity-60" />
                "Bot Name"
            </Button>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon)>
                    <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="min-w-40">
                    <DropdownMenuItem>"Filter by Group"</DropdownMenuItem>
                    <DropdownMenuItem>"Sort by Name"</DropdownMenuItem>
                    <DropdownMenuItem>"Export Data"</DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup35() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>
                <Icon icon=lucide::CHEVRON_LEFT_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>"1"</Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>"2"</Button>
            <Button variant=ButtonVariant::Default size=ButtonSize::Icon class="border-primary border">
                "3"
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>"4"</Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>"5"</Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>
                <Icon icon=lucide::CHEVRON_RIGHT_ICON decorative=false attr:aria-hidden="true" />
            </Button>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup36() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon class=cn!("bg-muted") attr:aria-label="List view">
                <Icon icon=lucide::LIST_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Grid view">
                <Icon icon=lucide::LAYOUT_GRID_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Table view">
                <Icon icon=lucide::TABLE_ICON decorative=false attr:aria-hidden="true" />
            </Button>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup37() -> impl IntoView {
    let zoom = RwSignal::new(100);
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Zoom out" on:click=move |_| zoom.set((zoom.get() - 10).max(10))>
                <Icon icon=lucide::MINUS_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <ButtonGroupText class="w-16 justify-center">
                {move || zoom.get().to_string()}
                "%"
            </ButtonGroupText>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Zoom in" on:click=move |_| zoom.set((zoom.get() + 10).min(200))>
                <Icon icon=lucide::PLUS_ICON decorative=false attr:aria-hidden="true" />
            </Button>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup38() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Skip back">
                <Icon icon=lucide::SKIP_BACK_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Play">
                <Icon icon=lucide::PLAY_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Skip forward">
                <Icon icon=lucide::SKIP_FORWARD_ICON decorative=false attr:aria-hidden="true" />
            </Button>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup39() -> impl IntoView {
    view! {
        <ButtonGroup class="**:data-[slot=button]:border-x-0">
            <Button variant=ButtonVariant::Default>"Save"</Button>
            <ButtonGroupSeparator class="bg-primary-foreground/10" />
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Default, ButtonSize::Icon).attr("aria-label", "More options")>
                    <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="w-40">
                    <DropdownMenuItem>"Save and publish"</DropdownMenuItem>
                    <DropdownMenuItem>"Save as draft"</DropdownMenuItem>
                    <DropdownMenuItem>"Save and exit"</DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup40() -> impl IntoView {
    view! {
        <ButtonGroup orientation=ButtonGroupOrientation::Vertical>
            <Button variant=ButtonVariant::Outline class=cn!("bg-muted justify-start")>"Dashboard"</Button>
            <Button variant=ButtonVariant::Outline class="justify-start">"Analytics"</Button>
            <Button variant=ButtonVariant::Outline class="justify-start">"Settings"</Button>
            <Button variant=ButtonVariant::Outline class="justify-start">"Help"</Button>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup41() -> impl IntoView {
    let active = RwSignal::new("claude".to_string());
    view! {
        <ButtonGroup>
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class(Signal::derive(move || cn!(if active.get() == "gpt4o" { "bg-muted" } else { "" }))).on_click(move || active.set("gpt4o".to_string()))>
                    <Icon icon=lucide::ZAP_ICON decorative=false attr:aria-hidden="true" />
                    "GPT-4o"
                    <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Xs>"Fast"</Badge>
                </TooltipTrigger>
                <TooltipContent>"128k context, fastest response"</TooltipContent>
            </Tooltip>
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class(Signal::derive(move || cn!(if active.get() == "claude" { "bg-muted" } else { "" }))).on_click(move || active.set("claude".to_string()))>
                    <Icon icon=lucide::BRAIN_ICON decorative=false attr:aria-hidden="true" />
                    "Claude"
                    <Badge variant=BadgeVariant::InfoLight size=BadgeSize::Xs>"Pro"</Badge>
                </TooltipTrigger>
                <TooltipContent>"200k context, best for analysis"</TooltipContent>
            </Tooltip>
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class(Signal::derive(move || cn!(if active.get() == "gemini" { "bg-muted" } else { "" }))).on_click(move || active.set("gemini".to_string()))>
                    <Icon icon=lucide::FLASK_CONICAL_ICON decorative=false attr:aria-hidden="true" />
                    "Gemini"
                    <Badge variant=BadgeVariant::WarningLight size=BadgeSize::Xs>"Preview"</Badge>
                </TooltipTrigger>
                <TooltipContent>"1M context, experimental"</TooltipContent>
            </Tooltip>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup42() -> impl IntoView {
    let active = RwSignal::new("market".to_string());
    view! {
        <ButtonGroup>
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class(Signal::derive(move || cn!(if active.get() == "market" { "bg-muted" } else { "" }))).on_click(move || active.set("market".to_string()))>
                    <Icon icon=lucide::TRENDING_UP_ICON decorative=false attr:aria-hidden="true" />
                    "Market"
                </TooltipTrigger>
                <TooltipContent class="max-w-52 text-center">
                    "Execute immediately at best available price"
                </TooltipContent>
            </Tooltip>
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class(Signal::derive(move || cn!(if active.get() == "limit" { "bg-muted" } else { "" }))).on_click(move || active.set("limit".to_string()))>
                    <Icon icon=lucide::TARGET_ICON decorative=false attr:aria-hidden="true" />
                    "Limit"
                </TooltipTrigger>
                <TooltipContent class="max-w-52 text-center">
                    "Execute only at your specified price or better"
                </TooltipContent>
            </Tooltip>
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class(Signal::derive(move || cn!(if active.get() == "stop" { "bg-muted" } else { "" }))).on_click(move || active.set("stop".to_string()))>
                    <Icon icon=lucide::SHIELD_ALERT_ICON decorative=false attr:aria-hidden="true" />
                    "Stop"
                </TooltipTrigger>
                <TooltipContent class="max-w-52 text-center">
                    "Trigger a market order at stop level"
                </TooltipContent>
            </Tooltip>
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class(Signal::derive(move || cn!(if active.get() == "stop-limit" { "bg-muted" } else { "" }))).on_click(move || active.set("stop-limit".to_string()))>
                    <Icon icon=lucide::SHIELD_CHECK_ICON decorative=false attr:aria-hidden="true" />
                    "Stop-Limit"
                </TooltipTrigger>
                <TooltipContent class="max-w-52 text-center">
                    "Trigger a limit order at stop level"
                </TooltipContent>
            </Tooltip>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup43() -> impl IntoView {
    let active = RwSignal::new(None::<String>);
    view! {
        <ButtonGroup>
            <Button variant=Signal::derive(move || if active.get().as_deref() == Some("buy") { ButtonVariant::Default } else { ButtonVariant::Outline }) on:click=move |_| active.set(if active.get().as_deref() == Some("buy") { None } else { Some("buy".to_string()) })>
                <Icon icon=lucide::TRENDING_UP_ICON decorative=false attr:aria-hidden="true" />
                "Buy"
            </Button>
            <Button variant=Signal::derive(move || if active.get().as_deref() == Some("hold") { ButtonVariant::Default } else { ButtonVariant::Outline }) on:click=move |_| active.set(if active.get().as_deref() == Some("hold") { None } else { Some("hold".to_string()) })>
                <Icon icon=lucide::MINUS_ICON decorative=false attr:aria-hidden="true" />
                "Hold"
            </Button>
            <Button variant=Signal::derive(move || if active.get().as_deref() == Some("sell") { ButtonVariant::Default } else { ButtonVariant::Outline }) on:click=move |_| active.set(if active.get().as_deref() == Some("sell") { None } else { Some("sell".to_string()) })>
                <Icon icon=lucide::TRENDING_DOWN_ICON decorative=false attr:aria-hidden="true" />
                "Sell"
            </Button>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup44() -> impl IntoView {
    let stage_index = RwSignal::new(2);
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Previous stage" disabled=Signal::derive(move || stage_index.get() == 0) on:click=move |_| stage_index.set(stage_index.get() - 1)>
                <Icon icon=lucide::CHEVRON_LEFT_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("min-w-36 justify-between")>
                    <span class="truncate">
                        {move || if stage_index.get() == 0 { "Lead" } else if stage_index.get() == 1 { "Qualified" } else if stage_index.get() == 2 { "Proposal" } else if stage_index.get() == 3 { "Negotiation" } else { "Closed Won" }}
                    </span>
                    <Icon icon=lucide::CHEVRONS_UP_DOWN_ICON decorative=false attr:aria-hidden="true" class="size-3.5 shrink-0 opacity-50" />
                </DropdownMenuTrigger>
                <DropdownMenuContent class="w-44">
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"Jump to stage"</DropdownMenuLabel>
                        <DropdownMenuItem on:click=move |_| stage_index.set(0)>
                            "Lead"
                            {move || (stage_index.get() == 0).then(|| view! {
                                    <Icon icon=lucide::CHECK_ICON decorative=false attr:aria-hidden="true" class="text-primary ml-auto size-3.5" />
                            })}
                        </DropdownMenuItem>
                        <DropdownMenuItem on:click=move |_| stage_index.set(1)>
                            "Qualified"
                            {move || (stage_index.get() == 1).then(|| view! {
                                    <Icon icon=lucide::CHECK_ICON decorative=false attr:aria-hidden="true" class="text-primary ml-auto size-3.5" />
                            })}
                        </DropdownMenuItem>
                        <DropdownMenuItem on:click=move |_| stage_index.set(2)>
                            "Proposal"
                            {move || (stage_index.get() == 2).then(|| view! {
                                    <Icon icon=lucide::CHECK_ICON decorative=false attr:aria-hidden="true" class="text-primary ml-auto size-3.5" />
                            })}
                        </DropdownMenuItem>
                        <DropdownMenuItem on:click=move |_| stage_index.set(3)>
                            "Negotiation"
                            {move || (stage_index.get() == 3).then(|| view! {
                                    <Icon icon=lucide::CHECK_ICON decorative=false attr:aria-hidden="true" class="text-primary ml-auto size-3.5" />
                            })}
                        </DropdownMenuItem>
                        <DropdownMenuItem on:click=move |_| stage_index.set(4)>
                            "Closed Won"
                            {move || (stage_index.get() == 4).then(|| view! {
                                    <Icon icon=lucide::CHECK_ICON decorative=false attr:aria-hidden="true" class="text-primary ml-auto size-3.5" />
                            })}
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Next stage" disabled=Signal::derive(move || stage_index.get() == 4) on:click=move |_| stage_index.set(stage_index.get() + 1)>
                <Icon icon=lucide::CHEVRON_RIGHT_ICON decorative=false attr:aria-hidden="true" />
            </Button>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup45() -> impl IntoView {
    let active = RwSignal::new("development".to_string());
    view! {
        <ButtonGroup>
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class(Signal::derive(move || cn!(if active.get() == "development" { "bg-muted" } else { "" }))).on_click(move || active.set("development".to_string()))>
                    <Icon icon=lucide::CODE2_ICON decorative=false attr:aria-hidden="true" />
                    "Dev"
                </TooltipTrigger>
                <TooltipContent>"Local development environment"</TooltipContent>
            </Tooltip>
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class(Signal::derive(move || cn!(if active.get() == "staging" { "bg-muted" } else { "" }))).on_click(move || active.set("staging".to_string()))>
                    <Icon icon=lucide::TEST_TUBE2_ICON decorative=false attr:aria-hidden="true" />
                    "Staging"
                </TooltipTrigger>
                <TooltipContent>"Pre-production mirror"</TooltipContent>
            </Tooltip>
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class(Signal::derive(move || cn!(if active.get() == "production" { "bg-muted" } else { "" }))).on_click(move || active.set("production".to_string()))>
                    <Icon icon=lucide::GLOBE_ICON decorative=false attr:aria-hidden="true" />
                    "Production"
                </TooltipTrigger>
                <TooltipContent>"Live environment — affects real users"</TooltipContent>
            </Tooltip>
            {move || (active.get() == "production").then(|| view! {
                    <ButtonGroupText class="bg-transparent">
                        <div class="bg-success size-1.5 rounded-full" />
                        <span>"Live"</span>
                    </ButtonGroupText>
            })}
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup46() -> impl IntoView {
    let active = RwSignal::new("1H".to_string());
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm class=Signal::derive(move || cn!("h-7 gap-1.5 px-2.5 text-xs tabular-nums", if active.get() == "1m" { "bg-muted" } else { "" })) on:click=move |_| active.set("1m".to_string())>
                <Icon icon=lucide::CLOCK_ICON decorative=false attr:aria-hidden="true" />
                "1m"
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm class=Signal::derive(move || cn!("h-7 gap-1.5 px-2.5 text-xs tabular-nums", if active.get() == "5m" { "bg-muted" } else { "" })) on:click=move |_| active.set("5m".to_string())>
                <Icon icon=lucide::CLOCK_ICON decorative=false attr:aria-hidden="true" />
                "5m"
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm class=Signal::derive(move || cn!("h-7 gap-1.5 px-2.5 text-xs tabular-nums", if active.get() == "1H" { "bg-muted" } else { "" })) on:click=move |_| active.set("1H".to_string())>
                <Icon icon=lucide::CLOCK_ICON decorative=false attr:aria-hidden="true" />
                "1H"
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm class=Signal::derive(move || cn!("h-7 gap-1.5 px-2.5 text-xs tabular-nums", if active.get() == "1D" { "bg-muted" } else { "" })) on:click=move |_| active.set("1D".to_string())>
                <Icon icon=lucide::CALENDAR_ICON decorative=false attr:aria-hidden="true" />
                "1D"
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm class=Signal::derive(move || cn!("h-7 gap-1.5 px-2.5 text-xs tabular-nums", if active.get() == "1W" { "bg-muted" } else { "" })) on:click=move |_| active.set("1W".to_string())>
                <Icon icon=lucide::CALENDAR_DAYS_ICON decorative=false attr:aria-hidden="true" />
                "1W"
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm class=Signal::derive(move || cn!("h-7 gap-1.5 px-2.5 text-xs tabular-nums", if active.get() == "Auto" { "bg-muted" } else { "" })) on:click=move |_| active.set("Auto".to_string())>
                <Icon icon=lucide::SPARKLES_ICON decorative=false attr:aria-hidden="true" />
                "Auto"
            </Button>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup47() -> impl IntoView {
    view! {
        <ButtonGroup class="**:data-[slot=button]:border-x-0">
            <Button variant=ButtonVariant::Default>
                <Icon icon=lucide::CHECK_ICON decorative=false attr:aria-hidden="true" />
                "Approve"
            </Button>
            <ButtonGroupSeparator class="bg-primary-foreground/20" />
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Default, ButtonSize::Icon).attr("aria-label", "More approval options")>
                    <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="w-52">
                    <DropdownMenuGroup>
                        <DropdownMenuItem>
                            <Icon icon=lucide::CHECK_CIRCLE_ICON decorative=false attr:aria-hidden="true" />
                            "Approve with Conditions"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::MESSAGE_SQUARE_ICON decorative=false attr:aria-hidden="true" />
                            "Request Changes"
                        </DropdownMenuItem>
                        <DropdownMenuItem variant=MenuItemVariant::Destructive>
                            <Icon icon=lucide::XICON decorative=false attr:aria-hidden="true" />
                            "Reject"
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup48() -> impl IntoView {
    let view = RwSignal::new("grid".to_string());
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline>
                <Icon icon=lucide::LIST_FILTER_ICON decorative=false attr:aria-hidden="true" />
                "Filter"
            </Button>
            <Button variant=ButtonVariant::Outline>
                <Icon icon=lucide::DOWNLOAD_ICON decorative=false attr:aria-hidden="true" />
                "Export CSV"
            </Button>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon).with_class("shrink-0").attr("aria-label", "More export options")>
                    <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="w-40">
                    <DropdownMenuGroup>
                        <DropdownMenuItem>
                            <Icon icon=lucide::FILE_SPREADSHEET_ICON decorative=false attr:aria-hidden="true" />
                            "Export Excel"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::FILE_JSON_ICON decorative=false attr:aria-hidden="true" />
                            "Export JSON"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::FILE_TEXT_ICON decorative=false attr:aria-hidden="true" />
                            "Export PDF"
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="Grid view" class=Signal::derive(move || cn!(if view.get() == "grid" { "bg-muted" } else { "" })) on:click=move |_| view.set("grid".to_string())>
                <Icon icon=lucide::LAYOUT_GRID_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon attr:aria-label="List view" class=Signal::derive(move || cn!(if view.get() == "list" { "bg-muted" } else { "" })) on:click=move |_| view.set("list".to_string())>
                <Icon icon=lucide::LIST_ICON decorative=false attr:aria-hidden="true" />
            </Button>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup49() -> impl IntoView {
    let active = RwSignal::new("dashboard".to_string());
    view! {
        <ButtonGroup orientation=ButtonGroupOrientation::Vertical>
            <Button variant=ButtonVariant::Outline class=Signal::derive(move || cn!("justify-start", if active.get() == "dashboard" { "bg-muted" } else { "" })) on:click=move |_| active.set("dashboard".to_string())>
                <Icon icon=lucide::LAYOUT_DASHBOARD_ICON decorative=false attr:aria-hidden="true" />
                "Dashboard"
            </Button>
            <Button variant=ButtonVariant::Outline class=Signal::derive(move || cn!("justify-start", if active.get() == "analytics" { "bg-muted" } else { "" })) on:click=move |_| active.set("analytics".to_string())>
                <Icon icon=lucide::BAR_CHART2_ICON decorative=false attr:aria-hidden="true" />
                "Analytics"
            </Button>
            <Button variant=ButtonVariant::Outline class=Signal::derive(move || cn!("justify-start", if active.get() == "settings" { "bg-muted" } else { "" })) on:click=move |_| active.set("settings".to_string())>
                <Icon icon=lucide::SETTINGS_ICON decorative=false attr:aria-hidden="true" />
                "Settings"
            </Button>
            <Button variant=ButtonVariant::Outline class=Signal::derive(move || cn!("justify-start", if active.get() == "help" { "bg-muted" } else { "" })) on:click=move |_| active.set("help".to_string())>
                <Icon icon=lucide::CIRCLE_HELP_ICON decorative=false attr:aria-hidden="true" />
                "Help"
            </Button>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup50() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm attr:aria-label="Filter">
                <Icon icon=lucide::FILTER_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm attr:aria-label="Sort">
                <Icon icon=lucide::ARROW_UP_DOWN_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <ButtonGroupSeparator />
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Sm).attr("aria-label", "More options")>
                    <Icon icon=lucide::MORE_HORIZONTAL_ICON decorative=false attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End side_offset=8.0>
                    <DropdownMenuGroup>
                        <DropdownMenuItem>
                            <Icon icon=lucide::COPY_ICON decorative=false attr:aria-hidden="true" />
                            "Copy link"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::SHARE2_ICON decorative=false attr:aria-hidden="true" />
                            "Share"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::DOWNLOAD_ICON decorative=false attr:aria-hidden="true" />
                            "Export"
                        </DropdownMenuItem>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem>
                            <Icon icon=lucide::SETTINGS_ICON decorative=false attr:aria-hidden="true" />
                            "Settings"
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup51() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm attr:aria-label="More options">
                <Icon icon=lucide::PLUS_ICON decorative=false attr:aria-hidden="true" />
                "New"
            </Button>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::IconSm)>
                    <Icon icon=lucide::MORE_HORIZONTAL_ICON decorative=false attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="w-40">
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"Create"</DropdownMenuLabel>
                        <DropdownMenuItem>
                            <Icon icon=lucide::USER_PLUS_ICON decorative=false attr:aria-hidden="true" />
                            "New Customer"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::SHOPPING_CART_ICON decorative=false attr:aria-hidden="true" />
                            "New Order"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::FILE_TEXT_ICON decorative=false attr:aria-hidden="true" />
                            "New Invoice"
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup52() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm attr:aria-label="Refresh">
                <Icon icon=lucide::REFRESH_CW_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>
                <Icon icon=lucide::SHARE2_ICON decorative=false attr:aria-hidden="true" />
                "Share"
            </Button>
            <ButtonGroupSeparator />
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Sm).attr("aria-label", "More options")>
                    <Icon icon=lucide::MORE_HORIZONTAL_ICON decorative=false attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="w-44" side_offset=9.0>
                    <DropdownMenuGroup>
                        <DropdownMenuItem>
                            <Icon icon=lucide::PENCIL_ICON decorative=false attr:aria-hidden="true" />
                            "Edit dashboard"
                        </DropdownMenuItem>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem>
                            <Icon icon=lucide::FILE_TEXT_ICON decorative=false attr:aria-hidden="true" />
                            "Export CSV"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::IMAGE_ICON decorative=false attr:aria-hidden="true" />
                            "Export PNG"
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup53() -> impl IntoView {
    view! {
        <div class="flex shrink-0 items-center gap-2">
            <AvatarGroup>
                <Avatar size=AvatarSize::Sm>
                    <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                    <AvatarFallback>"SC"</AvatarFallback>
                </Avatar>
                <Avatar size=AvatarSize::Sm>
                    <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                    <AvatarFallback>"AJ"</AvatarFallback>
                </Avatar>
            </AvatarGroup>
            <Separator orientation=Orientation::Vertical class="my-auto h-4" />
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>
                <Icon icon=lucide::EYE_ICON decorative=false attr:aria-hidden="true" />
                <span class="hidden md:block">"Preview"</span>
            </Button>
            <ButtonGroup class="**:data-[slot=button]:border-r-0">
                <Button size=ButtonSize::Sm>
                    <Icon icon=lucide::SEND_ICON decorative=false attr:aria-hidden="true" />
                    "Publish"
                </Button>
                <ButtonGroupSeparator class="bg-primary/72" />
                <DropdownMenu>
                    <DropdownMenuTrigger render=button_as(ButtonVariant::Default, ButtonSize::IconSm).with_class("border-primary-foreground/20 rounded-l-none border-l").attr("aria-label", "More publish options")>
                        <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false attr:aria-hidden="true" />
                    </DropdownMenuTrigger>
                    <DropdownMenuContent side_offset=8.0 align=Align::End class="w-48">
                        <DropdownMenuGroup>
                            <DropdownMenuItem>
                                <Icon icon=lucide::CALENDAR_ICON decorative=false class="size-4 opacity-60" attr:aria-hidden="true" />
                                "Schedule for later"
                            </DropdownMenuItem>
                            <DropdownMenuItem>
                                <Icon icon=lucide::FILE_ICON decorative=false class="size-4 opacity-60" attr:aria-hidden="true" />
                                "Save as draft"
                            </DropdownMenuItem>
                        </DropdownMenuGroup>
                    </DropdownMenuContent>
                </DropdownMenu>
            </ButtonGroup>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::IconSm).attr("aria-label", "More actions")>
                    <Icon icon=lucide::MORE_HORIZONTAL_ICON decorative=false attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent side_offset=8.0 align=Align::End class="w-40">
                    <DropdownMenuGroup>
                        <DropdownMenuItem>
                            <Icon icon=lucide::COPY_ICON decorative=false class="size-4 opacity-60" attr:aria-hidden="true" />
                            "Duplicate"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::HISTORY_ICON decorative=false class="size-4 opacity-60" attr:aria-hidden="true" />
                            "View history"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::ARCHIVE_ICON decorative=false class="size-4 opacity-60" attr:aria-hidden="true" />
                            "Archive"
                        </DropdownMenuItem>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem variant=MenuItemVariant::Destructive>
                            <Icon icon=lucide::TRASH_ICON decorative=false attr:aria-hidden="true" />
                            "Delete"
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}

#[component]
pub fn CButtonGroup54() -> impl IntoView {
    let service = RwSignal::new("Resend API".to_string());
    let environment = RwSignal::new("Production".to_string());
    let version = RwSignal::new("v2".to_string());
    view! {
        <ButtonGroup>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Sm).with_class("h-7 gap-1.5 text-xs font-normal").attr("aria-label", "Select API service")>
                    <Icon icon=lucide::CODE2_ICON decorative=false class="size-3.5 opacity-60" attr:aria-hidden="true" />
                    {move || service.get()}
                    <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false class="size-3 opacity-60" attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::Start class="w-40">
                    <DropdownMenuGroup>
                        <DropdownMenuItem on:click=move |_| service.set("Resend API".to_string())>
                            "Resend API"
                        </DropdownMenuItem>
                        <DropdownMenuItem on:click=move |_| service.set("Stripe API".to_string())>
                            "Stripe API"
                        </DropdownMenuItem>
                        <DropdownMenuItem on:click=move |_| service.set("GitHub API".to_string())>
                            "GitHub API"
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Sm).with_class("text-muted-foreground h-7 gap-1 text-xs font-normal").attr("aria-label", "Select environment")>
                    {move || environment.get()}
                    <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false class="size-3 opacity-60" attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::Start class="w-36">
                    <DropdownMenuGroup>
                        <DropdownMenuItem on:click=move |_| environment.set("Production".to_string())>
                            "Production"
                        </DropdownMenuItem>
                        <DropdownMenuItem on:click=move |_| environment.set("Staging".to_string())>
                            "Staging"
                        </DropdownMenuItem>
                        <DropdownMenuItem on:click=move |_| environment.set("Development".to_string())>
                            "Development"
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Sm).with_class("text-muted-foreground h-7 gap-1 font-mono text-xs").attr("aria-label", "Select API version")>
                    {move || version.get()}
                    <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false class="size-3 opacity-60" attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::Start class="w-24">
                    <DropdownMenuGroup>
                        <DropdownMenuItem on:click=move |_| version.set("v2".to_string())>
                            <span class="font-mono">"v2"</span>
                        </DropdownMenuItem>
                        <DropdownMenuItem on:click=move |_| version.set("v1".to_string())>
                            <span class="font-mono">"v1"</span>
                        </DropdownMenuItem>
                        <DropdownMenuItem on:click=move |_| version.set("beta".to_string())>
                            <span class="font-mono">"beta"</span>
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup55() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center gap-2">
            <ButtonGroup>
                <ButtonGroupText class="border-input bg-muted/40 text-muted-foreground gap-1.5 border px-2.5 text-xs">
                    <Icon icon=lucide::CREDIT_CARD_ICON decorative=false class="size-3.5 opacity-60" attr:aria-hidden="true" />
                    <span class="text-foreground font-medium tabular-nums">"USD 12,480"</span>
                </ButtonGroupText>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Hold"</Button>
            </ButtonGroup>
            <ButtonGroup class="**:data-[slot=button]:border-r-0">
                <Button size=ButtonSize::Sm>
                    <Icon icon=lucide::CHECK_ICON decorative=false attr:aria-hidden="true" />
                    "Release"
                </Button>
                <ButtonGroupSeparator class="bg-primary/72" />
                <DropdownMenu>
                    <DropdownMenuTrigger render=button_as(ButtonVariant::Default, ButtonSize::IconSm).with_class("border-primary-foreground/20 rounded-l-none border-l").attr("aria-label", "More payout actions")>
                        <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false attr:aria-hidden="true" />
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align=Align::End side_offset=8.0 class="w-44">
                        <DropdownMenuGroup>
                            <DropdownMenuItem>
                                <Icon icon=lucide::CALENDAR_ICON decorative=false class="size-4 opacity-60" attr:aria-hidden="true" />
                                "Schedule for Friday"
                            </DropdownMenuItem>
                            <DropdownMenuItem>
                                <Icon icon=lucide::CREDIT_CARD_ICON decorative=false class="size-4 opacity-60" attr:aria-hidden="true" />
                                "Change destination"
                            </DropdownMenuItem>
                            <DropdownMenuItem>
                                <Icon icon=lucide::FILE_TEXT_ICON decorative=false class="size-4 opacity-60" attr:aria-hidden="true" />
                                "Export receipt"
                            </DropdownMenuItem>
                            <DropdownMenuSeparator />
                            <DropdownMenuItem variant=MenuItemVariant::Destructive>
                                <Icon icon=lucide::XICON decorative=false attr:aria-hidden="true" />
                                "Cancel payout"
                            </DropdownMenuItem>
                        </DropdownMenuGroup>
                    </DropdownMenuContent>
                </DropdownMenu>
            </ButtonGroup>
        </div>
    }
}

#[component]
pub fn CButtonGroup56() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Xs>
                <Icon icon=lucide::PAPERCLIP_ICON decorative=false attr:aria-hidden="true" />
                "Q4-Product-Roadmap.pdf"
                <span class="opacity-60">
                    "("
                    {"2.4 MB"}
                    {")"}
                </span>
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::IconXs attr:aria-label="Download attachment">
                <Icon icon=lucide::DOWNLOAD_ICON decorative=false attr:aria-hidden="true" />
            </Button>
        </ButtonGroup>
    }
}

#[component]
pub fn CButtonGroup57() -> impl IntoView {
    let active = RwSignal::new("review".to_string());
    let limit = RwSignal::new("10k credits".to_string());
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm class=Signal::derive(move || cn!(if active.get() == "assist" { "bg-muted" } else { "" })) on:click=move |_| active.set("assist".to_string())>
                <Icon icon=lucide::MESSAGE_SQUARE_ICON decorative=false class="size-3.5 opacity-60" attr:aria-hidden="true" />
                "Assist"
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm class=Signal::derive(move || cn!(if active.get() == "review" { "bg-muted" } else { "" })) on:click=move |_| active.set("review".to_string())>
                <Icon icon=lucide::SHIELD_CHECK_ICON decorative=false class="size-3.5 opacity-60" attr:aria-hidden="true" />
                "Review"
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm class=Signal::derive(move || cn!(if active.get() == "auto" { "bg-muted" } else { "" })) on:click=move |_| active.set("auto".to_string())>
                <Icon icon=lucide::ZAP_ICON decorative=false class="size-3.5 opacity-60" attr:aria-hidden="true" />
                "Auto"
            </Button>
            <ButtonGroupSeparator />
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Sm).with_class("gap-1.5 text-xs").attr("aria-label", "Select credit cap")>
                    {move || limit.get()}
                    <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false class="size-3 opacity-60" attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="w-32">
                    <DropdownMenuGroup>
                        <DropdownMenuItem on:click=move |_| limit.set("2k credits".to_string())>
                            "2k credits"
                        </DropdownMenuItem>
                        <DropdownMenuItem on:click=move |_| limit.set("10k credits".to_string())>
                            "10k credits"
                        </DropdownMenuItem>
                        <DropdownMenuItem on:click=move |_| limit.set("Unlimited".to_string())>
                            "Unlimited"
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>
    }
}
