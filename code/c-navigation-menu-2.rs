use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CNavigationMenu2() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <NavigationMenu>
                <NavigationMenuList>
                    <NavigationMenuItem>
                        <NavigationMenuTrigger>"Components"</NavigationMenuTrigger>
                        <NavigationMenuContent>
                            <ul class="grid w-[400px] gap-2 md:w-[500px] md:grid-cols-2">
                                <li>
                                    <NavigationMenuLink render=As::a().attr("href", "#") class="flex flex-col items-start gap-2 p-3">
                                        <div class="text-sm leading-none font-medium">"Alert Dialog"</div>
                                        <p class="text-muted-foreground line-clamp-2 text-sm leading-snug">
                                            "A modal dialog that interrupts the user with important content."
                                        </p>
                                    </NavigationMenuLink>
                                </li>
                                <li>
                                    <NavigationMenuLink render=As::a().attr("href", "#") class="flex flex-col items-start gap-2 p-3">
                                        <div class="text-sm leading-none font-medium">"Hover Card"</div>
                                        <p class="text-muted-foreground line-clamp-2 text-sm leading-snug">
                                            "For sighted users to preview content available behind a link."
                                        </p>
                                    </NavigationMenuLink>
                                </li>
                                <li>
                                    <NavigationMenuLink render=As::a().attr("href", "#") class="flex flex-col items-start gap-2 p-3">
                                        <div class="text-sm leading-none font-medium">"Progress"</div>
                                        <p class="text-muted-foreground line-clamp-2 text-sm leading-snug">
                                            "Displays an indicator showing the completion progress of a task."
                                        </p>
                                    </NavigationMenuLink>
                                </li>
                                <li>
                                    <NavigationMenuLink render=As::a().attr("href", "#") class="flex flex-col items-start gap-2 p-3">
                                        <div class="text-sm leading-none font-medium">"Scroll-area"</div>
                                        <p class="text-muted-foreground line-clamp-2 text-sm leading-snug">
                                            "Visually or semantically separates content."
                                        </p>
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
