use leptos::prelude::*;
use rustui::*;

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
