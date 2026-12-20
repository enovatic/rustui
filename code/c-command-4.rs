use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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
