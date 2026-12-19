// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/navigation-menu (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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

#[component]
pub fn CNavigationMenu4() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <NavigationMenu>
                <NavigationMenuList>
                    <NavigationMenuItem>
                        <NavigationMenuTrigger>"Industries"</NavigationMenuTrigger>
                        <NavigationMenuContent>
                            <div class="w-[500px]">
                                <ul class="grid grid-cols-2 gap-1">
                                    <li>
                                        <NavigationMenuLink render=As::a().attr("href", "#") class="flex items-start gap-2 p-3">
                                            <Icon icon=lucide::USER_ICON />
                                            <div class="flex flex-col gap-0.5">
                                                <div class="text-sm leading-none font-medium">
                                                    "Individuals"
                                                </div>
                                                <p class="text-muted-foreground text-xs leading-snug">
                                                    "Keep your finances organized."
                                                </p>
                                            </div>
                                        </NavigationMenuLink>
                                    </li>
                                    <li>
                                        <NavigationMenuLink render=As::a().attr("href", "#") class="flex items-start gap-2 p-3">
                                            <Icon icon=lucide::BUILDING_ICON />
                                            <div class="flex flex-col gap-0.5">
                                                <div class="text-sm leading-none font-medium">"LLCs"</div>
                                                <p class="text-muted-foreground text-xs leading-snug">
                                                    "Benefit from tax write-offs."
                                                </p>
                                            </div>
                                        </NavigationMenuLink>
                                    </li>
                                    <li>
                                        <NavigationMenuLink render=As::a().attr("href", "#") class="flex items-start gap-2 p-3">
                                            <Icon icon=lucide::CIRCLE_DOLLAR_SIGN_ICON />
                                            <div class="flex flex-col gap-0.5">
                                                <div class="text-sm leading-none font-medium">
                                                    "Freelancers"
                                                </div>
                                                <p class="text-muted-foreground text-xs leading-snug">
                                                    "For independent workers."
                                                </p>
                                            </div>
                                        </NavigationMenuLink>
                                    </li>
                                    <li>
                                        <NavigationMenuLink render=As::a().attr("href", "#") class="flex items-start gap-2 p-3">
                                            <Icon icon=lucide::LAYOUT_GRID_ICON />
                                            <div class="flex flex-col gap-0.5">
                                                <div class="text-sm leading-none font-medium">
                                                    "Investors"
                                                </div>
                                                <p class="text-muted-foreground text-xs leading-snug">
                                                    "Make and grow your money."
                                                </p>
                                            </div>
                                        </NavigationMenuLink>
                                    </li>
                                    <li>
                                        <NavigationMenuLink render=As::a().attr("href", "#") class="flex items-start gap-2 p-3">
                                            <Icon icon=lucide::SPARKLES_ICON />
                                            <div class="flex flex-col gap-0.5">
                                                <div class="text-sm leading-none font-medium">
                                                    "Small businesses"
                                                </div>
                                                <p class="text-muted-foreground text-xs leading-snug">
                                                    "We take care of your taxes."
                                                </p>
                                            </div>
                                        </NavigationMenuLink>
                                    </li>
                                    <li>
                                        <NavigationMenuLink render=As::a().attr("href", "#") class="flex items-start gap-2 p-3">
                                            <Icon icon=lucide::CIRCLE_DOLLAR_SIGN_ICON />
                                            <div class="flex flex-col gap-0.5">
                                                <div class="text-sm leading-none font-medium">"Crypto"</div>
                                                <p class="text-muted-foreground text-xs leading-snug">
                                                    "For tech enthusiasts."
                                                </p>
                                            </div>
                                        </NavigationMenuLink>
                                    </li>
                                    <li>
                                        <NavigationMenuLink render=As::a().attr("href", "#") class="flex items-start gap-2 p-3">
                                            <Icon icon=lucide::BUILDING_ICON />
                                            <div class="flex flex-col gap-0.5">
                                                <div class="text-sm leading-none font-medium">
                                                    "Big companies"
                                                </div>
                                                <p class="text-muted-foreground text-xs leading-snug">
                                                    "Run your finances easily."
                                                </p>
                                            </div>
                                        </NavigationMenuLink>
                                    </li>
                                    <li>
                                        <NavigationMenuLink render=As::a().attr("href", "#") class="flex items-start gap-2 p-3">
                                            <Icon icon=lucide::RADIO_ICON />
                                            <div class="flex flex-col gap-0.5">
                                                <div class="text-sm leading-none font-medium">
                                                    "Investments"
                                                </div>
                                                <p class="text-muted-foreground text-xs leading-snug">
                                                    "Launch your ideas worldwide."
                                                </p>
                                            </div>
                                        </NavigationMenuLink>
                                    </li>
                                </ul>
                                <div class="mt-2 px-1 pb-1">
                                    <Button class="w-full" render=As::a().attr("href", "#") native_button=true>
                                        "Learn more"
                                    </Button>
                                </div>
                            </div>
                        </NavigationMenuContent>
                    </NavigationMenuItem>
                </NavigationMenuList>
            </NavigationMenu>
        </div>
    }
}
