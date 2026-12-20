use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CContextMenu8() -> impl IntoView {
    view! {
        <div class="flex w-full items-center justify-center p-12">
            <ContextMenu>
                <ContextMenuTrigger class="text-muted-foreground rounded-lg flex aspect-[2/0.5] w-full max-w-[300px] items-center justify-center border border-dashed text-sm">
                    "Right click here"
                </ContextMenuTrigger>
                <ContextMenuContent>
                    <ContextMenuGroup>
                        <ContextMenuItem>
                            <Icon icon=lucide::PENCIL_ICON />
                            "Edit"
                        </ContextMenuItem>
                        <ContextMenuItem>
                            <Icon icon=lucide::UPLOAD_ICON />
                            "Share"
                        </ContextMenuItem>
                    </ContextMenuGroup>
                    <ContextMenuSeparator />
                    <ContextMenuGroup>
                        <ContextMenuItem>
                            <Icon icon=lucide::ARCHIVE_ICON />
                            "Archive"
                        </ContextMenuItem>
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
