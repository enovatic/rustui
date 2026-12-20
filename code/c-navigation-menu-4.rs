use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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
