use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CContextMenu2() -> impl IntoView {
    view! {
        <div class="flex w-full items-center justify-center p-12">
            <ContextMenu>
                <ContextMenuTrigger class="text-muted-foreground rounded-lg flex aspect-[2/0.5] w-full max-w-[300px] items-center justify-center border border-dashed text-sm">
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
                    <ContextMenuGroup>
                        <ContextMenuItem variant=MenuItemVariant::Destructive>
                            <Icon icon=lucide::TRASH_ICON />
                            "Delete"
                        </ContextMenuItem>
                    </ContextMenuGroup>
                </ContextMenuContent>
            </ContextMenu>
        </div>
    }
}
