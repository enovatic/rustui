// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/breadcrumb (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CBreadcrumb1() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#">"Home"</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#">"Components"</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbPage>"Breadcrumb"</BreadcrumbPage>
                </BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}

#[component]
pub fn CBreadcrumb2() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#">"Home"</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <DropdownMenu>
                        <DropdownMenuTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::IconSm)>
                            <BreadcrumbEllipsis attr:aria-hidden="true" />
                            <span class="sr-only">"Toggle menu"</span>
                        </DropdownMenuTrigger>
                        <DropdownMenuContent align=Align::Start>
                            <DropdownMenuItem>"Documentation"</DropdownMenuItem>
                            <DropdownMenuItem>"Themes"</DropdownMenuItem>
                            <DropdownMenuItem>"GitHub"</DropdownMenuItem>
                        </DropdownMenuContent>
                    </DropdownMenu>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#">"Components"</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbPage>"Breadcrumb"</BreadcrumbPage>
                </BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}

#[component]
pub fn CBreadcrumb3() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink render=As::a().attr("href", "#")>"Home"</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbLink render=As::a().attr("href", "#")>"Components"</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbPage>"Breadcrumb"</BreadcrumbPage>
                </BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}

#[component]
pub fn CBreadcrumb4() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#">"Home"</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator>"/"</BreadcrumbSeparator>
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#">"Components"</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator>"/"</BreadcrumbSeparator>
                <BreadcrumbItem>
                    <BreadcrumbPage>"Breadcrumb"</BreadcrumbPage>
                </BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}

#[component]
pub fn CBreadcrumb5() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#" class="flex items-center gap-1.5">
                        <Icon icon=lucide::HOUSE_ICON class="size-4" />
                        "Home"
                    </BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#" class="flex items-center gap-1.5">
                        <Icon icon=lucide::LAYOUT_DASHBOARD_ICON class="size-4" />
                        "Components"
                    </BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbPage class="flex items-center gap-1.5">
                        <Icon icon=lucide::SETTINGS_ICON class="size-4" />
                        "Settings"
                    </BreadcrumbPage>
                </BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}

#[component]
pub fn CBreadcrumb6() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#">"Home"</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbEllipsis />
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#">"Projects"</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbPage>"ReUI"</BreadcrumbPage>
                </BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}

#[component]
pub fn CBreadcrumb7() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#" class="flex items-center gap-2">
                        <Avatar class="size-5 rounded-sm">
                            <AvatarImage src="https://github.com/vercel.png" />
                            <AvatarFallback>"VC"</AvatarFallback>
                        </Avatar>
                        "Vercel"
                    </BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#" class="flex items-center gap-2">
                        <Avatar class="size-5">
                            <AvatarImage src="https://github.com/shadcn.png" />
                            <AvatarFallback>"CN"</AvatarFallback>
                        </Avatar>
                        "@shadcn"
                    </BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbPage>"Projects"</BreadcrumbPage>
                </BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}

#[component]
pub fn CBreadcrumb8() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#">"Dashboard"</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator>
                    <Icon icon=lucide::CHEVRONS_RIGHT_ICON />
                </BreadcrumbSeparator>
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#">"Resources"</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator>
                    <Icon icon=lucide::CHEVRONS_RIGHT_ICON />
                </BreadcrumbSeparator>
                <BreadcrumbItem>
                    <BreadcrumbPage>"Documentation"</BreadcrumbPage>
                </BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}

#[component]
pub fn CBreadcrumb9() -> impl IntoView {
    view! {
        <Card class="p-2">
            <CardContent class="px-1 py-0">
                <Breadcrumb>
                    <BreadcrumbList class="gap-1.5 sm:gap-1.5">
                        <BreadcrumbItem>
                            <BreadcrumbLink attr:href="#" class="flex items-center gap-1.5">
                                <Icon icon=lucide::HOUSE_ICON decorative=false class="size-4" attr:aria-hidden="true" />
                                "Home"
                            </BreadcrumbLink>
                        </BreadcrumbItem>
                        <BreadcrumbSeparator />
                        <BreadcrumbItem>
                            <BreadcrumbLink attr:href="#">"Products"</BreadcrumbLink>
                        </BreadcrumbItem>
                        <BreadcrumbSeparator />
                        <BreadcrumbItem>
                            <BreadcrumbPage class="font-semibold">"Checkout"</BreadcrumbPage>
                        </BreadcrumbItem>
                    </BreadcrumbList>
                </Breadcrumb>
            </CardContent>
        </Card>
    }
}

#[component]
pub fn CBreadcrumb10() -> impl IntoView {
    view! {
        <Frame>
            <FramePanel class="gap-2 px-3! py-2!">
                <Breadcrumb>
                    <BreadcrumbList>
                        <BreadcrumbItem>
                            <BreadcrumbLink attr:href="#" class="flex items-center gap-1.5">
                                <Icon icon=lucide::HOUSE_ICON decorative=false class="size-4" attr:aria-hidden="true" />
                                "Home"
                            </BreadcrumbLink>
                        </BreadcrumbItem>
                        <BreadcrumbSeparator />
                        <BreadcrumbItem>
                            <BreadcrumbLink attr:href="#">"Products"</BreadcrumbLink>
                        </BreadcrumbItem>
                        <BreadcrumbSeparator />
                        <BreadcrumbItem>
                            <BreadcrumbPage class="font-semibold">"Checkout"</BreadcrumbPage>
                        </BreadcrumbItem>
                    </BreadcrumbList>
                </Breadcrumb>
            </FramePanel>
        </Frame>
    }
}

#[component]
pub fn CBreadcrumb11() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#" class="flex items-center gap-2">
                        "Inbox"
                        <Badge variant=BadgeVariant::DestructiveOutline size=BadgeSize::Sm class="rounded-full">
                            "3"
                        </Badge>
                    </BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#">"Labels"</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbPage>"Important"</BreadcrumbPage>
                </BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}

#[component]
pub fn CBreadcrumb12() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#" render=button_as(ButtonVariant::Outline, ButtonSize::Icon)>
                        <Icon icon=lucide::HOUSE_ICON class="size-4" />
                        <span class="sr-only">"Home"</span>
                    </BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#">"Help Center"</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator />
                <BreadcrumbItem>
                    <BreadcrumbPage>"Getting Started"</BreadcrumbPage>
                </BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}

#[component]
pub fn CBreadcrumb13() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList>
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#">"Home"</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator class="flex items-center">
                    <span class="bg-foreground/30 inline-flex h-0.5 w-2 shrink-0 rounded-full" />
                </BreadcrumbSeparator>
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#">"Components"</BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator class="flex items-center">
                    <span class="bg-foreground/30 inline-flex h-0.5 w-2 shrink-0 rounded-full" />
                </BreadcrumbSeparator>
                <BreadcrumbItem>
                    <BreadcrumbPage>"Breadcrumb"</BreadcrumbPage>
                </BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}

#[component]
pub fn CBreadcrumb14() -> impl IntoView {
    view! {
        <Breadcrumb>
            <BreadcrumbList class="sm:gap-1">
                <BreadcrumbItem>
                    <BreadcrumbLink render=button_as(ButtonVariant::Ghost, ButtonSize::Sm) attr:href="#">
                        <Icon icon=lucide::HOUSE_ICON />
                        "Home"
                    </BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator>
                    <Icon icon=lucide::CHEVRON_RIGHT_ICON />
                </BreadcrumbSeparator>
                <BreadcrumbItem>
                    <BreadcrumbLink attr:href="#" render=button_as(ButtonVariant::Ghost, ButtonSize::Sm)>
                        <Icon icon=lucide::LAYOUT_GRID_ICON />
                        "Workspace"
                    </BreadcrumbLink>
                </BreadcrumbItem>
                <BreadcrumbSeparator>
                    <Icon icon=lucide::CHEVRON_RIGHT_ICON />
                </BreadcrumbSeparator>
                <BreadcrumbItem>
                    <BreadcrumbPage>
                        <Button variant=ButtonVariant::Secondary size=ButtonSize::Sm>
                            <Icon icon=lucide::SETTINGS_ICON />
                            "Settings"
                        </Button>
                    </BreadcrumbPage>
                </BreadcrumbItem>
            </BreadcrumbList>
        </Breadcrumb>
    }
}

#[component]
pub fn CBreadcrumb15() -> impl IntoView {
    view! {
        <Frame spacing=FrameSpacing::Sm>
            <FramePanel>
                <Breadcrumb>
                    <BreadcrumbList class="gap-3">
                        <BreadcrumbItem>
                            <BreadcrumbLink attr:href="#" class="text-foreground flex items-center gap-2">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://github.com/vercel.png" />
                                    <AvatarFallback>"VC"</AvatarFallback>
                                </Avatar>
                            </BreadcrumbLink>
                        </BreadcrumbItem>
                        <BreadcrumbSeparator class="text-muted-foreground/60">"/"</BreadcrumbSeparator>
                        <BreadcrumbItem>
                            <BreadcrumbLink attr:href="#" class="flex items-center gap-3">
                                <Avatar class="size-6">
                                    <AvatarImage src="https://github.com/shadcn.png" class="object-cover" />
                                    <AvatarFallback>"MP"</AvatarFallback>
                                </Avatar>
                                <div class="flex flex-col">
                                    <span class="text-foreground leading-tight font-medium">"shadcn"</span>
                                    <span class="text-muted-foreground leading-tight">"ui@shadcn.com"</span>
                                </div>
                            </BreadcrumbLink>
                        </BreadcrumbItem>
                        <BreadcrumbSeparator class="text-muted-foreground/60">"/"</BreadcrumbSeparator>
                        <BreadcrumbItem>
                            <BreadcrumbPage class="flex items-center gap-2.5">
                                <span class="flex size-6 items-center justify-center rounded-md bg-sky-100 text-sky-500 dark:bg-sky-500/10 dark:text-sky-400">
                                    <Icon icon=lucide::FILE_TEXT_ICON class="size-3.5" />
                                </span>
                                <div class="flex flex-col">
                                    <span class="text-foreground leading-tight font-medium">"Document"</span>
                                    <span class="text-muted-foreground flex items-center gap-1 leading-tight">
                                        "agents.md"
                                    </span>
                                </div>
                            </BreadcrumbPage>
                        </BreadcrumbItem>
                    </BreadcrumbList>
                </Breadcrumb>
            </FramePanel>
        </Frame>
    }
}
