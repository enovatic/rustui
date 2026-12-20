use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CNavigationMenu3() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <NavigationMenu>
                <NavigationMenuList>
                    <NavigationMenuItem>
                        <NavigationMenuTrigger>"Status"</NavigationMenuTrigger>
                        <NavigationMenuContent>
                            <ul class="grid w-[200px] gap-2">
                                <li>
                                    <NavigationMenuLink render=As::a().attr("href", "#").with_class("flex items-center gap-2")>
                                        <Icon icon=lucide::CIRCLE_ALERT_ICON />
                                        "Backlog"
                                    </NavigationMenuLink>
                                </li>
                                <li>
                                    <NavigationMenuLink render=As::a().attr("href", "#").with_class("flex items-center gap-2")>
                                        <Icon icon=lucide::CIRCLE_CHECK_ICON />
                                        "Done"
                                    </NavigationMenuLink>
                                </li>
                            </ul>
                        </NavigationMenuContent>
                    </NavigationMenuItem>
                </NavigationMenuList>
            </NavigationMenu>
        </div>
    }
}
