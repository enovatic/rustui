use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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
