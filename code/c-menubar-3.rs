use leptos::prelude::*;
use rustui::*;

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
