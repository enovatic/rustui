use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CContextMenu10() -> impl IntoView {
    view! {
        <div class="flex w-full items-center justify-center p-12">
            <Dialog>
                <DialogTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                    "Open Dialog"
                </DialogTrigger>
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>"Context Menu Example"</DialogTitle>
                        <DialogDescription>
                            "Right click on the area below to see the context menu."
                        </DialogDescription>
                    </DialogHeader>
                    <ContextMenu>
                        <ContextMenuTrigger class="text-muted-foreground rounded-lg flex aspect-[2/0.5] w-full items-center justify-center border border-dashed text-sm">
                            "Right click here"
                        </ContextMenuTrigger>
                        <ContextMenuContent>
                            <ContextMenuGroup>
                                <ContextMenuItem>
                                    <Icon icon=lucide::COPY_ICON />
                                    "Copy"
                                </ContextMenuItem>
                                <ContextMenuItem>
                                    <Icon icon=lucide::SCISSORS_ICON />
                                    "Cut"
                                </ContextMenuItem>
                                <ContextMenuItem>
                                    <Icon icon=lucide::CLIPBOARD_ICON />
                                    "Paste"
                                </ContextMenuItem>
                            </ContextMenuGroup>
                            <ContextMenuSeparator />
                            <ContextMenuSub>
                                <ContextMenuSubTrigger>"More Options"</ContextMenuSubTrigger>
                                <ContextMenuSubContent>
                                    <ContextMenuGroup>
                                        <ContextMenuItem>"Save Page..."</ContextMenuItem>
                                        <ContextMenuItem>"Create Shortcut..."</ContextMenuItem>
                                        <ContextMenuItem>"Name Window..."</ContextMenuItem>
                                    </ContextMenuGroup>
                                    <ContextMenuSeparator />
                                    <ContextMenuGroup>
                                        <ContextMenuItem>"Developer Tools"</ContextMenuItem>
                                    </ContextMenuGroup>
                                </ContextMenuSubContent>
                            </ContextMenuSub>
                            <ContextMenuSeparator />
                            <ContextMenuGroup>
                                <ContextMenuItem variant=MenuItemVariant::Destructive>
                                    <Icon icon=lucide::TRASH_ICON />
                                    "Delete"
                                </ContextMenuItem>
                            </ContextMenuGroup>
                        </ContextMenuContent>
                    </ContextMenu>
                </DialogContent>
            </Dialog>
        </div>
    }
}
