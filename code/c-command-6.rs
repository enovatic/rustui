use leptos::prelude::*;
use rustui::*;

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
