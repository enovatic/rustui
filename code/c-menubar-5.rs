use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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
