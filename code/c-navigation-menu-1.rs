use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CNavigationMenu1() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <NavigationMenu>
                <NavigationMenuList>
                    <NavigationMenuItem>
                        <NavigationMenuTrigger>"Getting started"</NavigationMenuTrigger>
                        <NavigationMenuContent>
                            <ul class="w-80">
                                <li>
                                    <NavigationMenuLink render=As::a().attr("href", "#")>
                                        <div class="flex flex-col gap-1 px-1">
                                            <div class="font-medium">"Introduction"</div>
                                            <div class="text-muted-foreground line-clamp-2 text-sm">
                                                "Re-usable components built with Tailwind CSS."
                                            </div>
                                        </div>
                                    </NavigationMenuLink>
                                </li>
                                <li>
                                    <NavigationMenuLink render=As::a().attr("href", "#")>
                                        <div class="flex flex-col gap-1 px-1">
                                            <div class="font-medium">"Installation"</div>
                                            <div class="text-muted-foreground line-clamp-2 text-sm">
                                                "How to install dependencies and structure your app."
                                            </div>
                                        </div>
                                    </NavigationMenuLink>
                                </li>
                            </ul>
                        </NavigationMenuContent>
                    </NavigationMenuItem>
                    <NavigationMenuItem>
                        <NavigationMenuLink render=As::a().attr("href", "#") class=navigation_menu_trigger_style()>
                            "Documentation"
                        </NavigationMenuLink>
                    </NavigationMenuItem>
                </NavigationMenuList>
            </NavigationMenu>
        </div>
    }
}
