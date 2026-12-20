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
