use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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
