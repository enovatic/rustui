// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/command (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CCommand1() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs p-0">
            <CardContent class="p-0">
                <Command class="**:data-[selected=true]:bg-muted **:data-selected:bg-transparent">
                    <CommandInput attr:placeholder="Type a command or search..." />
                    <CommandList>
                        <CommandEmpty>"No results found."</CommandEmpty>
                        <CommandGroup heading="Suggestions">
                            <CommandItem>
                                <Icon icon=lucide::CALENDAR_ICON />
                                <span>"Calendar"</span>
                            </CommandItem>
                            <CommandItem>
                                <Icon icon=lucide::SMILE_ICON />
                                <span>"Search Emoji"</span>
                            </CommandItem>
                            <CommandItem disabled=true>
                                <Icon icon=lucide::CALCULATOR_ICON />
                                <span>"Calculator"</span>
                            </CommandItem>
                        </CommandGroup>
                        <CommandSeparator />
                        <CommandGroup heading="Settings">
                            <CommandItem>
                                <Icon icon=lucide::USER_ICON />
                                <span>"Profile"</span>
                                <CommandShortcut>"⌘P"</CommandShortcut>
                            </CommandItem>
                            <CommandItem>
                                <Icon icon=lucide::CREDIT_CARD_ICON />
                                <span>"Billing"</span>
                                <CommandShortcut>"⌘B"</CommandShortcut>
                            </CommandItem>
                            <CommandItem>
                                <Icon icon=lucide::SETTINGS_ICON />
                                <span>"Settings"</span>
                                <CommandShortcut>"⌘S"</CommandShortcut>
                            </CommandItem>
                        </CommandGroup>
                    </CommandList>
                </Command>
            </CardContent>
        </Card>
    }
}

#[component]
pub fn CCommand2() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <Button on:click=move |_| open.set(true) variant=ButtonVariant::Outline>"Open Command"</Button>
        <CommandDialog open=open on_open_change=move |next| open.set(next)>
            <Command class="**:data-[selected=true]:bg-muted **:data-selected:bg-transparent">
                <CommandInput attr:placeholder="Type a command or search..." />
                <CommandList>
                    <CommandEmpty>"No results found."</CommandEmpty>
                    <CommandGroup heading="Settings">
                        <CommandItem>
                            <Icon icon=lucide::USER_ICON />
                            <span>"Profile"</span>
                            <CommandShortcut>"⌘P"</CommandShortcut>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::CREDIT_CARD_ICON />
                            <span>"Billing"</span>
                            <CommandShortcut>"⌘B"</CommandShortcut>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::SETTINGS_ICON />
                            <span>"Settings"</span>
                            <CommandShortcut>"⌘S"</CommandShortcut>
                        </CommandItem>
                    </CommandGroup>
                </CommandList>
            </Command>
        </CommandDialog>
    }
}

#[component]
pub fn CCommand3() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <Button on:click=move |_| open.set(true) variant=ButtonVariant::Outline>"Open Command"</Button>
        <CommandDialog open=open on_open_change=move |next| open.set(next)>
            <Command class="**:data-[selected=true]:bg-muted **:data-selected:bg-transparent">
                <CommandInput attr:placeholder="Type a command or search..." />
                <CommandList>
                    <CommandEmpty>"No results found."</CommandEmpty>
                    <CommandGroup heading="Suggestions">
                        <CommandItem>
                            <Icon icon=lucide::CALENDAR_ICON />
                            <span>"Calendar"</span>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::SMILE_ICON />
                            <span>"Search Emoji"</span>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::CALCULATOR_ICON />
                            <span>"Calculator"</span>
                        </CommandItem>
                    </CommandGroup>
                    <CommandSeparator />
                    <CommandGroup heading="Settings">
                        <CommandItem>
                            <Icon icon=lucide::USER_ICON />
                            <span>"Profile"</span>
                            <CommandShortcut>"⌘P"</CommandShortcut>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::CREDIT_CARD_ICON />
                            <span>"Billing"</span>
                            <CommandShortcut>"⌘B"</CommandShortcut>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::SETTINGS_ICON />
                            <span>"Settings"</span>
                            <CommandShortcut>"⌘S"</CommandShortcut>
                        </CommandItem>
                    </CommandGroup>
                </CommandList>
            </Command>
        </CommandDialog>
    }
}

#[component]
pub fn CCommand4() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <Button on:click=move |_| open.set(true) variant=ButtonVariant::Outline>"Open Command"</Button>
        <CommandDialog open=open on_open_change=move |next| open.set(next)>
            <Command class="**:data-[selected=true]:bg-muted **:data-selected:bg-transparent">
                <CommandInput attr:placeholder="Type a command or search..." />
                <CommandList>
                    <CommandEmpty>"No results found."</CommandEmpty>
                    <CommandGroup heading="Navigation">
                        <CommandItem>
                            <Icon icon=lucide::HOUSE_ICON />
                            <span>"Home"</span>
                            <CommandShortcut>"⌘H"</CommandShortcut>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::INBOX_ICON />
                            <span>"Inbox"</span>
                            <CommandShortcut>"⌘I"</CommandShortcut>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::FILE_TEXT_ICON />
                            <span>"Documents"</span>
                            <CommandShortcut>"⌘D"</CommandShortcut>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::FOLDER_ICON />
                            <span>"Folders"</span>
                            <CommandShortcut>"⌘F"</CommandShortcut>
                        </CommandItem>
                    </CommandGroup>
                    <CommandSeparator />
                    <CommandGroup heading="Actions">
                        <CommandItem>
                            <Icon icon=lucide::PLUS_ICON />
                            <span>"New File"</span>
                            <CommandShortcut>"⌘N"</CommandShortcut>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::FOLDER_PLUS_ICON />
                            <span>"New Folder"</span>
                            <CommandShortcut>"⇧⌘N"</CommandShortcut>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::COPY_ICON />
                            <span>"Copy"</span>
                            <CommandShortcut>"⌘C"</CommandShortcut>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::SCISSORS_ICON />
                            <span>"Cut"</span>
                            <CommandShortcut>"⌘X"</CommandShortcut>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::CLIPBOARD_ICON />
                            <span>"Paste"</span>
                            <CommandShortcut>"⌘V"</CommandShortcut>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::TRASH_ICON />
                            <span>"Delete"</span>
                            <CommandShortcut>"⌫"</CommandShortcut>
                        </CommandItem>
                    </CommandGroup>
                    <CommandSeparator />
                    <CommandGroup heading="View">
                        <CommandItem>
                            <Icon icon=lucide::LAYOUT_GRID_ICON />
                            <span>"Grid View"</span>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::LIST_ICON />
                            <span>"List View"</span>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::ZOOM_IN_ICON />
                            <span>"Zoom In"</span>
                            <CommandShortcut>"⌘+"</CommandShortcut>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::ZOOM_OUT_ICON />
                            <span>"Zoom Out"</span>
                            <CommandShortcut>"⌘-"</CommandShortcut>
                        </CommandItem>
                    </CommandGroup>
                    <CommandSeparator />
                    <CommandGroup heading="Account">
                        <CommandItem>
                            <Icon icon=lucide::USER_ICON />
                            <span>"Profile"</span>
                            <CommandShortcut>"⌘P"</CommandShortcut>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::CREDIT_CARD_ICON />
                            <span>"Billing"</span>
                            <CommandShortcut>"⌘B"</CommandShortcut>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::SETTINGS_ICON />
                            <span>"Settings"</span>
                            <CommandShortcut>"⌘S"</CommandShortcut>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::BELL_ICON />
                            <span>"Notifications"</span>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::HELP_CIRCLE_ICON />
                            <span>"Help & Support"</span>
                        </CommandItem>
                    </CommandGroup>
                    <CommandSeparator />
                    <CommandGroup heading="Tools">
                        <CommandItem>
                            <Icon icon=lucide::CALCULATOR_ICON />
                            <span>"Calculator"</span>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::CALENDAR_ICON />
                            <span>"Calendar"</span>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::IMAGE_ICON />
                            <span>"Image Editor"</span>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::CODE_ICON />
                            <span>"Code Editor"</span>
                        </CommandItem>
                    </CommandGroup>
                </CommandList>
            </Command>
        </CommandDialog>
    }
}

#[component]
pub fn CCommand5() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <Button on:click=move |_| open.set(true) variant=ButtonVariant::Outline class="w-52">
            <Icon icon=lucide::SEARCH_ICON class="size-4" />
            "Search files..."
            <Kbd class="ml-auto">"⌘K"</Kbd>
        </Button>
        <CommandDialog open=open on_open_change=move |next| open.set(next)>
            <Command class="**:data-[selected=true]:bg-muted **:data-selected:bg-transparent">
                <CommandInput attr:placeholder="Search files by name..." />
                <CommandList>
                    <CommandEmpty>"No files found."</CommandEmpty>
                    <CommandGroup heading="Files">
                        <CommandItem class="gap-2.5">
                            <Icon icon=lucide::FILE_ICON class="size-4 shrink-0" />
                            <div class="flex flex-1 items-center gap-2">
                                <span class="font-medium">"page.tsx"</span>
                                <span class="text-muted-foreground truncate text-xs">"src/app/page.tsx"</span>
                            </div>
                            <div class="ml-auto" data-slot="command-shortcut">
                                <Badge variant=BadgeVariant::Outline size=BadgeSize::Sm>"tsx"</Badge>
                            </div>
                        </CommandItem>
                        <CommandItem class="gap-2.5">
                            <Icon icon=lucide::FILE_ICON class="size-4 shrink-0" />
                            <div class="flex flex-1 items-center gap-2">
                                <span class="font-medium">"layout.tsx"</span>
                                <span class="text-muted-foreground truncate text-xs">
                                    "src/app/layout.tsx"
                                </span>
                            </div>
                            <div class="ml-auto" data-slot="command-shortcut">
                                <Badge variant=BadgeVariant::Outline size=BadgeSize::Sm>"tsx"</Badge>
                            </div>
                        </CommandItem>
                        <CommandItem class="gap-2.5">
                            <Icon icon=lucide::FILE_ICON class="size-4 shrink-0" />
                            <div class="flex flex-1 items-center gap-2">
                                <span class="font-medium">"globals.css"</span>
                                <span class="text-muted-foreground truncate text-xs">
                                    "src/styles/globals.css"
                                </span>
                            </div>
                            <div class="ml-auto" data-slot="command-shortcut">
                                <Badge variant=BadgeVariant::Outline size=BadgeSize::Sm>"css"</Badge>
                            </div>
                        </CommandItem>
                        <CommandItem class="gap-2.5">
                            <Icon icon=lucide::FILE_ICON class="size-4 shrink-0" />
                            <div class="flex flex-1 items-center gap-2">
                                <span class="font-medium">"utils.ts"</span>
                                <span class="text-muted-foreground truncate text-xs">"src/lib/utils.ts"</span>
                            </div>
                            <div class="ml-auto" data-slot="command-shortcut">
                                <Badge variant=BadgeVariant::Outline size=BadgeSize::Sm>"ts"</Badge>
                            </div>
                        </CommandItem>
                        <CommandItem class="gap-2.5">
                            <Icon icon=lucide::FILE_ICON class="size-4 shrink-0" />
                            <div class="flex flex-1 items-center gap-2">
                                <span class="font-medium">"api.ts"</span>
                                <span class="text-muted-foreground truncate text-xs">"src/lib/api.ts"</span>
                            </div>
                            <div class="ml-auto" data-slot="command-shortcut">
                                <Badge variant=BadgeVariant::Outline size=BadgeSize::Sm>"ts"</Badge>
                            </div>
                        </CommandItem>
                        <CommandItem class="gap-2.5">
                            <Icon icon=lucide::FILE_ICON class="size-4 shrink-0" />
                            <div class="flex flex-1 items-center gap-2">
                                <span class="font-medium">"button.tsx"</span>
                                <span class="text-muted-foreground truncate text-xs">
                                    "src/components/ui/button.tsx"
                                </span>
                            </div>
                            <div class="ml-auto" data-slot="command-shortcut">
                                <Badge variant=BadgeVariant::Outline size=BadgeSize::Sm>"tsx"</Badge>
                            </div>
                        </CommandItem>
                        <CommandItem class="gap-2.5">
                            <Icon icon=lucide::FILE_ICON class="size-4 shrink-0" />
                            <div class="flex flex-1 items-center gap-2">
                                <span class="font-medium">"package.json"</span>
                                <span class="text-muted-foreground truncate text-xs">"package.json"</span>
                            </div>
                            <div class="ml-auto" data-slot="command-shortcut">
                                <Badge variant=BadgeVariant::Outline size=BadgeSize::Sm>"json"</Badge>
                            </div>
                        </CommandItem>
                        <CommandItem class="gap-2.5">
                            <Icon icon=lucide::FILE_ICON class="size-4 shrink-0" />
                            <div class="flex flex-1 items-center gap-2">
                                <span class="font-medium">"README.md"</span>
                                <span class="text-muted-foreground truncate text-xs">"README.md"</span>
                            </div>
                            <div class="ml-auto" data-slot="command-shortcut">
                                <Badge variant=BadgeVariant::Outline size=BadgeSize::Sm>"md"</Badge>
                            </div>
                        </CommandItem>
                    </CommandGroup>
                </CommandList>
            </Command>
        </CommandDialog>
    }
}

#[component]
pub fn CCommand6() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <Button on:click=move |_| open.set(true) variant=ButtonVariant::Outline>"Search Users"</Button>
        <CommandDialog open=open on_open_change=move |next| open.set(next)>
            <Command class="**:data-[selected=true]:bg-muted **:data-selected:bg-transparent">
                <CommandInput attr:placeholder="Search by name or email..." />
                <CommandList>
                    <CommandEmpty>"No users found."</CommandEmpty>
                    <CommandGroup heading="Team Members">
                        <CommandItem class="gap-2 py-2">
                            <Avatar class="size-6 shrink-0">
                                <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                                <AvatarFallback class="text-xs">"AJ"</AvatarFallback>
                            </Avatar>
                            <div class="flex flex-1 flex-col">
                                <span class="text-sm font-medium">"Alex Johnson"</span>
                                <span class="text-muted-foreground text-xs">"alex@example.com"</span>
                            </div>
                            <div class="ml-auto" data-slot="command-shortcut">
                                <Badge variant=BadgeVariant::PrimaryLight size=BadgeSize::Sm>"Admin"</Badge>
                            </div>
                        </CommandItem>
                        <CommandItem class="gap-2 py-2">
                            <Avatar class="size-6 shrink-0">
                                <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                <AvatarFallback class="text-xs">"SC"</AvatarFallback>
                            </Avatar>
                            <div class="flex flex-1 flex-col">
                                <span class="text-sm font-medium">"Sarah Chen"</span>
                                <span class="text-muted-foreground text-xs">"sarah@example.com"</span>
                            </div>
                            <div class="ml-auto" data-slot="command-shortcut">
                                <Badge variant=BadgeVariant::InfoLight size=BadgeSize::Sm>"Editor"</Badge>
                            </div>
                        </CommandItem>
                        <CommandItem class="gap-2 py-2">
                            <Avatar class="size-6 shrink-0">
                                <AvatarImage src="https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80" alt="David Kim" />
                                <AvatarFallback class="text-xs">"DK"</AvatarFallback>
                            </Avatar>
                            <div class="flex flex-1 flex-col">
                                <span class="text-sm font-medium">"David Kim"</span>
                                <span class="text-muted-foreground text-xs">"david@example.com"</span>
                            </div>
                            <div class="ml-auto" data-slot="command-shortcut">
                                <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm>"Viewer"</Badge>
                            </div>
                        </CommandItem>
                        <CommandItem class="gap-2 py-2">
                            <Avatar class="size-6 shrink-0">
                                <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" />
                                <AvatarFallback class="text-xs">"EW"</AvatarFallback>
                            </Avatar>
                            <div class="flex flex-1 flex-col">
                                <span class="text-sm font-medium">"Emma Wilson"</span>
                                <span class="text-muted-foreground text-xs">"emma@example.com"</span>
                            </div>
                            <div class="ml-auto" data-slot="command-shortcut">
                                <Badge variant=BadgeVariant::PrimaryLight size=BadgeSize::Sm>"Admin"</Badge>
                            </div>
                        </CommandItem>
                        <CommandItem class="gap-2 py-2">
                            <Avatar class="size-6 shrink-0">
                                <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                                <AvatarFallback class="text-xs">"MR"</AvatarFallback>
                            </Avatar>
                            <div class="flex flex-1 flex-col">
                                <span class="text-sm font-medium">"Michael Rodriguez"</span>
                                <span class="text-muted-foreground text-xs">"michael@example.com"</span>
                            </div>
                            <div class="ml-auto" data-slot="command-shortcut">
                                <Badge variant=BadgeVariant::InfoLight size=BadgeSize::Sm>"Editor"</Badge>
                            </div>
                        </CommandItem>
                    </CommandGroup>
                </CommandList>
            </Command>
        </CommandDialog>
    }
}

#[component]
pub fn CCommand7() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <Button on:click=move |_| open.set(true) variant=ButtonVariant::Outline>"Quick Actions"</Button>
        <CommandDialog open=open on_open_change=move |next| open.set(next)>
            <Command class="**:data-[selected=true]:bg-muted **:data-selected:bg-transparent">
                <CommandInput attr:placeholder="What do you need?" />
                <CommandList>
                    <CommandEmpty>"No actions found."</CommandEmpty>
                    <CommandGroup heading="Create">
                        <CommandItem>
                            <Icon icon=lucide::PLUS_ICON />
                            <span>"New Project"</span>
                            <CommandShortcut>"⌘N"</CommandShortcut>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::FILE_TEXT_ICON />
                            <span>"New Document"</span>
                            <CommandShortcut>"⌘⇧N"</CommandShortcut>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::USER_PLUS_ICON />
                            <span>"Invite Member"</span>
                            <CommandShortcut>"⌘I"</CommandShortcut>
                        </CommandItem>
                    </CommandGroup>
                    <CommandSeparator />
                    <CommandGroup heading="Navigate">
                        <CommandItem>
                            <Icon icon=lucide::HOUSE_ICON />
                            <span>"Go to Dashboard"</span>
                            <CommandShortcut>"⌘D"</CommandShortcut>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::INBOX_ICON />
                            <span>"Go to Inbox"</span>
                            <CommandShortcut>"⌘⇧I"</CommandShortcut>
                        </CommandItem>
                    </CommandGroup>
                    <CommandSeparator />
                    <CommandGroup heading="System">
                        <CommandItem>
                            <Icon icon=lucide::MOON_ICON />
                            <span>"Toggle Dark Mode"</span>
                            <CommandShortcut>"⌘⇧D"</CommandShortcut>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::LOG_OUT_ICON />
                            <span>"Sign Out"</span>
                            <CommandShortcut>"⌘Q"</CommandShortcut>
                        </CommandItem>
                    </CommandGroup>
                </CommandList>
            </Command>
        </CommandDialog>
    }
}

#[component]
pub fn CCommand8() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <Button on:click=move |_| open.set(true) variant=ButtonVariant::Outline>"Search Everything"</Button>
        <CommandDialog open=open on_open_change=move |next| open.set(next)>
            <Command class="**:data-[selected=true]:bg-muted **:data-selected:bg-transparent">
                <CommandInput attr:placeholder="Search or jump to..." />
                <CommandList>
                    <CommandEmpty>"No results found."</CommandEmpty>
                    <CommandGroup heading="Favorites">
                        <CommandItem>
                            <Icon icon=lucide::STAR_ICON class="text-yellow-500" />
                            <span>"Design System"</span>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::STAR_ICON class="text-yellow-500" />
                            <span>"API Documentation"</span>
                        </CommandItem>
                    </CommandGroup>
                    <CommandSeparator />
                    <CommandGroup heading="Recent">
                        <CommandItem>
                            <Icon icon=lucide::CLOCK_ICON class="text-muted-foreground" />
                            <span>"Dashboard Analytics"</span>
                            <div class="ml-auto" data-slot="command-shortcut">
                                <span>"2m ago"</span>
                            </div>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::CLOCK_ICON class="text-muted-foreground" />
                            <span>"User Settings"</span>
                            <div class="ml-auto" data-slot="command-shortcut">
                                <span>"15m ago"</span>
                            </div>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::CLOCK_ICON class="text-muted-foreground" />
                            <div class="flex flex-1 items-center justify-between">
                                <span>"Team Members"</span>
                                <div class="ml-auto" data-slot="command-shortcut">
                                    <span>"1h ago"</span>
                                </div>
                            </div>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::CLOCK_ICON class="text-muted-foreground" />
                            <span>"Billing & Plans"</span>
                            <div class="ml-auto" data-slot="command-shortcut">
                                <span>"2h ago"</span>
                            </div>
                        </CommandItem>
                    </CommandGroup>
                    <CommandSeparator />
                    <CommandGroup heading="Quick Links">
                        <CommandItem>
                            <Icon icon=lucide::BOOK_OPEN_ICON />
                            <span>"Documentation"</span>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::LIFE_BUOY_ICON />
                            <span>"Help & Support"</span>
                        </CommandItem>
                        <CommandItem>
                            <Icon icon=lucide::MESSAGE_SQUARE_ICON />
                            <span>"Contact Us"</span>
                        </CommandItem>
                    </CommandGroup>
                </CommandList>
            </Command>
        </CommandDialog>
    }
}
