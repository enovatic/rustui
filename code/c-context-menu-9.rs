use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CContextMenu9() -> impl IntoView {
    view! {
        <div class="flex w-full items-center justify-center p-12">
            <div class="flex flex-wrap justify-center gap-2">
                <ContextMenu>
                    <ContextMenuTrigger class="text-muted-foreground rounded-lg flex aspect-[2/0.5] items-center justify-center border border-dashed p-4 text-sm capitalize">
                        "inline start"
                    </ContextMenuTrigger>
                    <ContextMenuContent side=Side::InlineStart>
                        <ContextMenuGroup>
                            <ContextMenuItem>"Back"</ContextMenuItem>
                            <ContextMenuItem>"Forward"</ContextMenuItem>
                            <ContextMenuItem>"Reload"</ContextMenuItem>
                        </ContextMenuGroup>
                    </ContextMenuContent>
                </ContextMenu>
                <ContextMenu>
                    <ContextMenuTrigger class="text-muted-foreground rounded-lg flex aspect-[2/0.5] items-center justify-center border border-dashed p-4 text-sm capitalize">
                        "left"
                    </ContextMenuTrigger>
                    <ContextMenuContent side=Side::Left>
                        <ContextMenuGroup>
                            <ContextMenuItem>"Back"</ContextMenuItem>
                            <ContextMenuItem>"Forward"</ContextMenuItem>
                            <ContextMenuItem>"Reload"</ContextMenuItem>
                        </ContextMenuGroup>
                    </ContextMenuContent>
                </ContextMenu>
                <ContextMenu>
                    <ContextMenuTrigger class="text-muted-foreground rounded-lg flex aspect-[2/0.5] items-center justify-center border border-dashed p-4 text-sm capitalize">
                        "top"
                    </ContextMenuTrigger>
                    <ContextMenuContent side=Side::Top>
                        <ContextMenuGroup>
                            <ContextMenuItem>"Back"</ContextMenuItem>
                            <ContextMenuItem>"Forward"</ContextMenuItem>
                            <ContextMenuItem>"Reload"</ContextMenuItem>
                        </ContextMenuGroup>
                    </ContextMenuContent>
                </ContextMenu>
                <ContextMenu>
                    <ContextMenuTrigger class="text-muted-foreground rounded-lg flex aspect-[2/0.5] items-center justify-center border border-dashed p-4 text-sm capitalize">
                        "bottom"
                    </ContextMenuTrigger>
                    <ContextMenuContent side=Side::Bottom>
                        <ContextMenuGroup>
                            <ContextMenuItem>"Back"</ContextMenuItem>
                            <ContextMenuItem>"Forward"</ContextMenuItem>
                            <ContextMenuItem>"Reload"</ContextMenuItem>
                        </ContextMenuGroup>
                    </ContextMenuContent>
                </ContextMenu>
                <ContextMenu>
                    <ContextMenuTrigger class="text-muted-foreground rounded-lg flex aspect-[2/0.5] items-center justify-center border border-dashed p-4 text-sm capitalize">
                        "right"
                    </ContextMenuTrigger>
                    <ContextMenuContent side=Side::Right>
                        <ContextMenuGroup>
                            <ContextMenuItem>"Back"</ContextMenuItem>
                            <ContextMenuItem>"Forward"</ContextMenuItem>
                            <ContextMenuItem>"Reload"</ContextMenuItem>
                        </ContextMenuGroup>
                    </ContextMenuContent>
                </ContextMenu>
                <ContextMenu>
                    <ContextMenuTrigger class="text-muted-foreground rounded-lg flex aspect-[2/0.5] items-center justify-center border border-dashed p-4 text-sm capitalize">
                        "inline end"
                    </ContextMenuTrigger>
                    <ContextMenuContent side=Side::InlineEnd>
                        <ContextMenuGroup>
                            <ContextMenuItem>"Back"</ContextMenuItem>
                            <ContextMenuItem>"Forward"</ContextMenuItem>
                            <ContextMenuItem>"Reload"</ContextMenuItem>
                        </ContextMenuGroup>
                    </ContextMenuContent>
                </ContextMenu>
            </div>
        </div>
    }
}
