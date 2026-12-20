use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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
