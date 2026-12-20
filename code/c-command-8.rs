use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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
