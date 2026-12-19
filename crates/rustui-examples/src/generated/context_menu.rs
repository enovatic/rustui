// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/context-menu (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CContextMenu1() -> impl IntoView {
    view! {
        <div class="flex w-full items-center justify-center p-12">
            <ContextMenu>
                <ContextMenuTrigger class="text-muted-foreground rounded-lg flex aspect-[2/0.5] w-full max-w-[300px] items-center justify-center border border-dashed text-sm">
                    "Right click here"
                </ContextMenuTrigger>
                <ContextMenuContent>
                    <ContextMenuGroup>
                        <ContextMenuItem>"Back"</ContextMenuItem>
                        <ContextMenuItem disabled=true>"Forward"</ContextMenuItem>
                        <ContextMenuItem>"Reload"</ContextMenuItem>
                    </ContextMenuGroup>
                </ContextMenuContent>
            </ContextMenu>
        </div>
    }
}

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

#[component]
pub fn CContextMenu4() -> impl IntoView {
    view! {
        <div class="flex w-full items-center justify-center p-12">
            <ContextMenu>
                <ContextMenuTrigger class="text-muted-foreground rounded-lg flex aspect-[2/0.5] w-full max-w-[300px] items-center justify-center border border-dashed text-sm">
                    "Right click here"
                </ContextMenuTrigger>
                <ContextMenuContent>
                    <ContextMenuGroup>
                        <ContextMenuItem>
                            "Copy"
                            <ContextMenuShortcut>"⌘C"</ContextMenuShortcut>
                        </ContextMenuItem>
                        <ContextMenuItem>
                            "Cut"
                            <ContextMenuShortcut>"⌘X"</ContextMenuShortcut>
                        </ContextMenuItem>
                    </ContextMenuGroup>
                    <ContextMenuSub>
                        <ContextMenuSubTrigger>"More Tools"</ContextMenuSubTrigger>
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
                            <ContextMenuSeparator />
                            <ContextMenuGroup>
                                <ContextMenuItem variant=MenuItemVariant::Destructive>
                                    "Delete"
                                </ContextMenuItem>
                            </ContextMenuGroup>
                        </ContextMenuSubContent>
                    </ContextMenuSub>
                </ContextMenuContent>
            </ContextMenu>
        </div>
    }
}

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

#[component]
pub fn CContextMenu7() -> impl IntoView {
    let user = RwSignal::new("pedro".to_string());
    let theme = RwSignal::new("light".to_string());
    view! {
        <div class="flex w-full items-center justify-center p-12">
            <ContextMenu>
                <ContextMenuTrigger class="text-muted-foreground rounded-lg flex aspect-[2/0.5] w-full max-w-[300px] items-center justify-center border border-dashed text-sm">
                    "Right click here"
                </ContextMenuTrigger>
                <ContextMenuContent>
                    <ContextMenuGroup>
                        <ContextMenuLabel>"People"</ContextMenuLabel>
                        <ContextMenuRadioGroup value=user on_value_change=move |next| user.set(next)>
                            <ContextMenuRadioItem value="pedro">"Pedro Duarte"</ContextMenuRadioItem>
                            <ContextMenuRadioItem value="colm">"Colm Tuite"</ContextMenuRadioItem>
                        </ContextMenuRadioGroup>
                    </ContextMenuGroup>
                    <ContextMenuSeparator />
                    <ContextMenuGroup>
                        <ContextMenuLabel>"Theme"</ContextMenuLabel>
                        <ContextMenuRadioGroup value=theme on_value_change=move |next| theme.set(next)>
                            <ContextMenuRadioItem value="light">"Light"</ContextMenuRadioItem>
                            <ContextMenuRadioItem value="dark">"Dark"</ContextMenuRadioItem>
                            <ContextMenuRadioItem value="system">"System"</ContextMenuRadioItem>
                        </ContextMenuRadioGroup>
                    </ContextMenuGroup>
                </ContextMenuContent>
            </ContextMenu>
        </div>
    }
}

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
