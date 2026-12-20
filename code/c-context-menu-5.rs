use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CContextMenu5() -> impl IntoView {
    view! {
        <div class="flex w-full items-center justify-center p-12">
            <ContextMenu>
                <ContextMenuTrigger class="text-muted-foreground rounded-lg flex aspect-[2/0.5] w-full max-w-[300px] items-center justify-center border border-dashed text-sm">
                    "Right click here"
                </ContextMenuTrigger>
                <ContextMenuContent>
                    <ContextMenuGroup>
                        <ContextMenuLabel>"File"</ContextMenuLabel>
                        <ContextMenuItem>
                            "New File"
                            <ContextMenuShortcut>"⌘N"</ContextMenuShortcut>
                        </ContextMenuItem>
                        <ContextMenuItem>
                            "Open File"
                            <ContextMenuShortcut>"⌘O"</ContextMenuShortcut>
                        </ContextMenuItem>
                        <ContextMenuItem>
                            "Save"
                            <ContextMenuShortcut>"⌘S"</ContextMenuShortcut>
                        </ContextMenuItem>
                    </ContextMenuGroup>
                    <ContextMenuSeparator />
                    <ContextMenuGroup>
                        <ContextMenuLabel>"Edit"</ContextMenuLabel>
                        <ContextMenuItem>
                            "Undo"
                            <ContextMenuShortcut>"⌘Z"</ContextMenuShortcut>
                        </ContextMenuItem>
                        <ContextMenuItem>
                            "Redo"
                            <ContextMenuShortcut>"⇧⌘Z"</ContextMenuShortcut>
                        </ContextMenuItem>
                    </ContextMenuGroup>
                    <ContextMenuSeparator />
                    <ContextMenuGroup>
                        <ContextMenuItem>
                            "Cut"
                            <ContextMenuShortcut>"⌘X"</ContextMenuShortcut>
                        </ContextMenuItem>
                        <ContextMenuItem>
                            "Copy"
                            <ContextMenuShortcut>"⌘C"</ContextMenuShortcut>
                        </ContextMenuItem>
                        <ContextMenuItem>
                            "Paste"
                            <ContextMenuShortcut>"⌘V"</ContextMenuShortcut>
                        </ContextMenuItem>
                    </ContextMenuGroup>
                    <ContextMenuSeparator />
                    <ContextMenuGroup>
                        <ContextMenuItem variant=MenuItemVariant::Destructive>
                            "Delete"
                            <ContextMenuShortcut>"⌫"</ContextMenuShortcut>
                        </ContextMenuItem>
                    </ContextMenuGroup>
                </ContextMenuContent>
            </ContextMenu>
        </div>
    }
}
