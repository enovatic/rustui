use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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
