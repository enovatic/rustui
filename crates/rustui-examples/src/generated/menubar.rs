// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/menubar (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CMenubar1() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Menubar>
                <MenubarMenu>
                    <MenubarTrigger>"File"</MenubarTrigger>
                    <MenubarContent>
                        <MenubarItem>
                            "New Tab "
                            <MenubarShortcut>"⌘T"</MenubarShortcut>
                        </MenubarItem>
                        <MenubarItem>
                            "New Window "
                            <MenubarShortcut>"⌘N"</MenubarShortcut>
                        </MenubarItem>
                        <MenubarItem disabled=true>"New Incognito Window"</MenubarItem>
                        <MenubarSeparator />
                        <MenubarItem>
                            "Print… "
                            <MenubarShortcut>"⌘P"</MenubarShortcut>
                        </MenubarItem>
                    </MenubarContent>
                </MenubarMenu>
                <MenubarMenu>
                    <MenubarTrigger>"Edit"</MenubarTrigger>
                    <MenubarContent>
                        <MenubarItem>
                            "Undo "
                            <MenubarShortcut>"⌘Z"</MenubarShortcut>
                        </MenubarItem>
                        <MenubarItem>
                            "Redo "
                            <MenubarShortcut>"⇧⌘Z"</MenubarShortcut>
                        </MenubarItem>
                        <MenubarSeparator />
                        <MenubarItem>"Cut"</MenubarItem>
                        <MenubarItem>"Copy"</MenubarItem>
                        <MenubarItem>"Paste"</MenubarItem>
                    </MenubarContent>
                </MenubarMenu>
            </Menubar>
        </div>
    }
}

#[component]
pub fn CMenubar2() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Menubar>
                <MenubarMenu>
                    <MenubarTrigger>"File"</MenubarTrigger>
                    <MenubarContent>
                        <MenubarSub>
                            <MenubarSubTrigger>"Share"</MenubarSubTrigger>
                            <MenubarSubContent>
                                <MenubarItem>"Email link"</MenubarItem>
                                <MenubarItem>"Messages"</MenubarItem>
                                <MenubarItem>"Notes"</MenubarItem>
                            </MenubarSubContent>
                        </MenubarSub>
                        <MenubarSeparator />
                        <MenubarItem>
                            "Print… "
                            <MenubarShortcut>"⌘P"</MenubarShortcut>
                        </MenubarItem>
                    </MenubarContent>
                </MenubarMenu>
                <MenubarMenu>
                    <MenubarTrigger>"Edit"</MenubarTrigger>
                    <MenubarContent>
                        <MenubarSub>
                            <MenubarSubTrigger>"Find"</MenubarSubTrigger>
                            <MenubarSubContent>
                                <MenubarItem>"Find…"</MenubarItem>
                                <MenubarItem>"Find Next"</MenubarItem>
                                <MenubarItem>"Find Previous"</MenubarItem>
                            </MenubarSubContent>
                        </MenubarSub>
                    </MenubarContent>
                </MenubarMenu>
            </Menubar>
        </div>
    }
}

#[component]
pub fn CMenubar3() -> impl IntoView {
    let theme = RwSignal::new("system".to_string());
    view! {
        <div class="flex items-center justify-center">
            <Menubar>
                <MenubarMenu>
                    <MenubarTrigger>"View"</MenubarTrigger>
                    <MenubarContent class="w-64">
                        <MenubarCheckboxItem>"Always Show Bookmarks Bar"</MenubarCheckboxItem>
                        <MenubarCheckboxItem checked=true>"Always Show Full URLs"</MenubarCheckboxItem>
                    </MenubarContent>
                </MenubarMenu>
                <MenubarMenu>
                    <MenubarTrigger>"Theme"</MenubarTrigger>
                    <MenubarContent>
                        <MenubarRadioGroup value=theme on_value_change=move |next| theme.set(next)>
                            <MenubarRadioItem value="light">"Light"</MenubarRadioItem>
                            <MenubarRadioItem value="dark">"Dark"</MenubarRadioItem>
                            <MenubarRadioItem value="system">"System"</MenubarRadioItem>
                        </MenubarRadioGroup>
                    </MenubarContent>
                </MenubarMenu>
            </Menubar>
        </div>
    }
}

#[component]
pub fn CMenubar4() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Menubar>
                <MenubarMenu>
                    <MenubarTrigger>"File"</MenubarTrigger>
                    <MenubarContent>
                        <MenubarItem>
                            <Icon icon=lucide::FILE_ICON />
                            "New File "
                            <MenubarShortcut>"⌘N"</MenubarShortcut>
                        </MenubarItem>
                        <MenubarItem>
                            <Icon icon=lucide::FOLDER_ICON />
                            "Open Folder"
                        </MenubarItem>
                        <MenubarSeparator />
                        <MenubarItem>
                            <Icon icon=lucide::SAVE_ICON />
                            "Save "
                            <MenubarShortcut>"⌘S"</MenubarShortcut>
                        </MenubarItem>
                    </MenubarContent>
                </MenubarMenu>
                <MenubarMenu>
                    <MenubarTrigger>"Account"</MenubarTrigger>
                    <MenubarContent>
                        <MenubarGroup>
                            <MenubarItem>
                                <Icon icon=lucide::USER_ICON />
                                "Profile"
                            </MenubarItem>
                            <MenubarSeparator />
                            <MenubarItem variant=MenuItemVariant::Destructive>
                                <Icon icon=lucide::LOG_OUT_ICON />
                                "Sign out"
                            </MenubarItem>
                        </MenubarGroup>
                    </MenubarContent>
                </MenubarMenu>
            </Menubar>
        </div>
    }
}

#[component]
pub fn CMenubar5() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Menubar>
                <MenubarMenu>
                    <MenubarTrigger>"Format"</MenubarTrigger>
                    <MenubarContent>
                        <MenubarItem>
                            <Icon icon=lucide::BOLD_ICON />
                            "Bold "
                            <MenubarShortcut>"⌘B"</MenubarShortcut>
                        </MenubarItem>
                        <MenubarItem>
                            <Icon icon=lucide::ITALIC_ICON />
                            "Italic "
                            <MenubarShortcut>"⌘I"</MenubarShortcut>
                        </MenubarItem>
                        <MenubarSeparator />
                        <MenubarCheckboxItem checked=true>"Strikethrough"</MenubarCheckboxItem>
                        <MenubarCheckboxItem>"Code"</MenubarCheckboxItem>
                    </MenubarContent>
                </MenubarMenu>
                <MenubarMenu>
                    <MenubarTrigger>"Insert"</MenubarTrigger>
                    <MenubarContent>
                        <MenubarSub>
                            <MenubarSubTrigger>
                                <Icon icon=lucide::IMAGE_ICON />
                                "Media"
                            </MenubarSubTrigger>
                            <MenubarSubContent>
                                <MenubarItem>"Image"</MenubarItem>
                                <MenubarItem>"Video"</MenubarItem>
                            </MenubarSubContent>
                        </MenubarSub>
                        <MenubarSeparator />
                        <MenubarItem>
                            <Icon icon=lucide::LINK_ICON />
                            "Link "
                            <MenubarShortcut>"⌘K"</MenubarShortcut>
                        </MenubarItem>
                    </MenubarContent>
                </MenubarMenu>
            </Menubar>
        </div>
    }
}
