use leptos::prelude::*;
use rustui::*;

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
