use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CContextMenu3() -> impl IntoView {
    view! {
        <div class="flex w-full items-center justify-center p-12">
            <ContextMenu>
                <ContextMenuTrigger class="text-muted-foreground rounded-lg flex aspect-[2/0.5] w-full max-w-[300px] items-center justify-center border border-dashed text-sm">
                    "Right click here"
                </ContextMenuTrigger>
                <ContextMenuContent>
                    <ContextMenuGroup>
                        <ContextMenuItem>
                            "Back"
                            <ContextMenuShortcut>"⌘["</ContextMenuShortcut>
                        </ContextMenuItem>
                        <ContextMenuItem disabled=true>
                            "Forward"
                            <ContextMenuShortcut>"⌘]"</ContextMenuShortcut>
                        </ContextMenuItem>
                        <ContextMenuItem>
                            "Reload"
                            <ContextMenuShortcut>"⌘R"</ContextMenuShortcut>
                        </ContextMenuItem>
                    </ContextMenuGroup>
                    <ContextMenuSeparator />
                    <ContextMenuGroup>
                        <ContextMenuItem>
                            "Save"
                            <ContextMenuShortcut>"⌘S"</ContextMenuShortcut>
                        </ContextMenuItem>
                        <ContextMenuItem>
                            "Save As..."
                            <ContextMenuShortcut>"⇧⌘S"</ContextMenuShortcut>
                        </ContextMenuItem>
                    </ContextMenuGroup>
                </ContextMenuContent>
            </ContextMenu>
        </div>
    }
}
