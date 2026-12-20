use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CContextMenu6() -> impl IntoView {
    view! {
        <div class="flex w-full items-center justify-center p-12">
            <ContextMenu>
                <ContextMenuTrigger class="text-muted-foreground rounded-lg flex aspect-[2/0.5] w-full max-w-[300px] items-center justify-center border border-dashed text-sm">
                    "Right click here"
                </ContextMenuTrigger>
                <ContextMenuContent>
                    <ContextMenuGroup>
                        <ContextMenuCheckboxItem default_checked=true>
                            "Show Bookmarks Bar"
                        </ContextMenuCheckboxItem>
                        <ContextMenuCheckboxItem>"Show Full URLs"</ContextMenuCheckboxItem>
                        <ContextMenuCheckboxItem default_checked=true>
                            "Show Developer Tools"
                        </ContextMenuCheckboxItem>
                    </ContextMenuGroup>
                </ContextMenuContent>
            </ContextMenu>
        </div>
    }
}
