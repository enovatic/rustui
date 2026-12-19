// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/tooltip (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CTooltip1() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-fit")>
                    "Show Tooltip"
                </TooltipTrigger>
                <TooltipContent>
                    <p class="text-sm">"Add to library"</p>
                </TooltipContent>
            </Tooltip>
        </div>
    }
}

#[component]
pub fn CTooltip2() -> impl IntoView {
    view! {
        <div class="grid max-w-xs grid-cols-3 gap-2">
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full")>
                    "Inline start"
                </TooltipTrigger>
                <TooltipContent side=Side::InlineStart>
                    <p class="text-sm">"Add to library"</p>
                </TooltipContent>
            </Tooltip>
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full")>
                    "Left"
                </TooltipTrigger>
                <TooltipContent side=Side::Left>
                    <p class="text-sm">"Add to library"</p>
                </TooltipContent>
            </Tooltip>
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full")>
                    "Top"
                </TooltipTrigger>
                <TooltipContent side=Side::Top>
                    <p class="text-sm">"Add to library"</p>
                </TooltipContent>
            </Tooltip>
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full")>
                    "Bottom"
                </TooltipTrigger>
                <TooltipContent side=Side::Bottom>
                    <p class="text-sm">"Add to library"</p>
                </TooltipContent>
            </Tooltip>
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full")>
                    "Right"
                </TooltipTrigger>
                <TooltipContent side=Side::Right>
                    <p class="text-sm">"Add to library"</p>
                </TooltipContent>
            </Tooltip>
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full")>
                    "Inline end"
                </TooltipTrigger>
                <TooltipContent side=Side::InlineEnd>
                    <p class="text-sm">"Add to library"</p>
                </TooltipContent>
            </Tooltip>
        </div>
    }
}

#[component]
pub fn CTooltip3() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Icon).attr("aria-label", "More information")>
                    <Icon icon=lucide::INFO_ICON />
                </TooltipTrigger>
                <TooltipContent>
                    <p class="text-center text-sm">"Additional information and help context."</p>
                </TooltipContent>
            </Tooltip>
        </div>
    }
}

#[component]
pub fn CTooltip4() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::IconSm).attr("aria-label", "Save")>
                    <Icon icon=lucide::SAVE_ICON />
                </TooltipTrigger>
                <TooltipContent class="pr-1.5">
                    <div class="flex items-center gap-2 text-sm">
                        "Save Changes "
                        <Kbd>"S"</Kbd>
                    </div>
                </TooltipContent>
            </Tooltip>
        </div>
    }
}

#[component]
pub fn CTooltip5() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon).attr("aria-label", "Notifications")>
                    <div class="relative">
                        <Icon icon=lucide::INFO_ICON />
                        <Badge variant=BadgeVariant::Destructive size=BadgeSize::Xs class="absolute -top-3.5 -right-3.5">
                            "3"
                        </Badge>
                    </div>
                </TooltipTrigger>
                <TooltipContent class="p-3">
                    <div class="flex flex-col gap-2">
                        <div class="flex items-center justify-between gap-2">
                            <span class="font-medium">"Notifications"</span>
                            <Badge variant=BadgeVariant::Destructive size=BadgeSize::Xs>"3 new"</Badge>
                        </div>
                        <div class="flex flex-col gap-1 opacity-80">
                            <p>"• Sarah commented on your PR"</p>
                            <p>"• Build #421 completed"</p>
                            <p>"• New team member joined"</p>
                        </div>
                        <a href="#" class="flex items-center gap-1 font-medium underline underline-offset-2">
                            "View all"
                            <Icon icon=lucide::ARROW_RIGHT_ICON class="size-3.5" />
                        </a>
                    </div>
                </TooltipContent>
            </Tooltip>
        </div>
    }
}

#[component]
pub fn CTooltip6() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-fit")>
                    "System Status"
                </TooltipTrigger>
                <TooltipContent class="p-2">
                    <div class="flex flex-col gap-2">
                        <div class="flex items-center justify-between gap-4">
                            <span class="font-medium">"API"</span>
                            <Badge variant=BadgeVariant::Success size=BadgeSize::Sm>"Operational"</Badge>
                        </div>
                        <div class="flex items-center justify-between gap-4">
                            <span class="font-medium">"Database"</span>
                            <Badge variant=BadgeVariant::Info size=BadgeSize::Sm>"Operational"</Badge>
                        </div>
                        <div class="flex items-center justify-between gap-4">
                            <span class="font-medium">"CDN"</span>
                            <Badge variant=BadgeVariant::Warning size=BadgeSize::Sm>"Degraded"</Badge>
                        </div>
                        <p class="text-[10px] opacity-80">"Updated 2 min ago"</p>
                    </div>
                </TooltipContent>
            </Tooltip>
        </div>
    }
}

#[component]
pub fn CTooltip7() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <p class="text-sm">
                "Verified domain"
                {" "}
                <Tooltip>
                    <TooltipTrigger class="text-muted-foreground align-middle">
                        <Icon icon=lucide::BADGE_CHECK_ICON decorative=false class="size-4 text-emerald-600" attr:aria-hidden="true" />
                    </TooltipTrigger>
                    <TooltipContent>
                        <div class="flex items-center gap-2">
                            <Badge variant=BadgeVariant::Success size=BadgeSize::Sm>"Verified"</Badge>
                            <p>"Domain ownership has been confirmed."</p>
                        </div>
                    </TooltipContent>
                </Tooltip>
            </p>
        </div>
    }
}

#[component]
pub fn CTooltip8() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <TooltipProvider>
                <div class="flex items-center gap-1">
                    <Tooltip>
                        <TooltipTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::IconSm).attr("aria-label", "Bold")>
                            <Icon icon=lucide::BOLD_ICON decorative=false attr:aria-hidden="true" />
                        </TooltipTrigger>
                        <TooltipContent>"Bold"</TooltipContent>
                    </Tooltip>
                    <Tooltip>
                        <TooltipTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::IconSm).attr("aria-label", "Italic")>
                            <Icon icon=lucide::ITALIC_ICON decorative=false attr:aria-hidden="true" />
                        </TooltipTrigger>
                        <TooltipContent>"Italic"</TooltipContent>
                    </Tooltip>
                    <Tooltip>
                        <TooltipTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::IconSm).attr("aria-label", "Underline")>
                            <Icon icon=lucide::UNDERLINE_ICON decorative=false attr:aria-hidden="true" />
                        </TooltipTrigger>
                        <TooltipContent>"Underline"</TooltipContent>
                    </Tooltip>
                    <div class="flex items-center">
                        <Separator orientation=Orientation::Vertical class="mx-1 h-5 leading-none" />
                    </div>
                    <Tooltip>
                        <TooltipTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::IconSm).attr("aria-label", "Image")>
                            <Icon icon=lucide::IMAGE_ICON decorative=false attr:aria-hidden="true" />
                        </TooltipTrigger>
                        <TooltipContent>"Insert Image"</TooltipContent>
                    </Tooltip>
                </div>
            </TooltipProvider>
        </div>
    }
}

#[component]
pub fn CTooltip9() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon).attr("aria-label", "Warning")>
                    <Icon icon=lucide::ALERT_TRIANGLE_ICON />
                </TooltipTrigger>
                <TooltipContent>
                    <div class="flex items-center gap-2 text-sm">
                        <Icon icon=lucide::ALERT_TRIANGLE_ICON class="size-4 shrink-0" />
                        "This action cannot be undone"
                    </div>
                </TooltipContent>
            </Tooltip>
        </div>
    }
}

#[component]
pub fn CTooltip10() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon).attr("aria-label", "Pro feature")>
                    <Icon icon=lucide::LOCK_ICON />
                </TooltipTrigger>
                <TooltipContent class="max-w-64 p-3">
                    <div class="flex flex-col gap-1.5">
                        <div class="flex items-center gap-2">
                            <span class="text-sm font-semibold">"Advanced Analytics"</span>
                            <Badge variant=BadgeVariant::Success size=BadgeSize::Sm>"Pro"</Badge>
                        </div>
                        <p class="text-xs opacity-80">
                            "Unlock detailed insights, custom reports, and real-time dashboards."
                        </p>
                        <Button size=ButtonSize::Sm class="border-border/40 border">
                            "Upgrade to Pro"
                            <Icon icon=lucide::ARROW_RIGHT_ICON />
                        </Button>
                    </div>
                </TooltipContent>
            </Tooltip>
        </div>
    }
}

#[component]
pub fn CTooltip11() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center p-3">
            <TooltipProvider>
                <Tooltip>
                    <TooltipTrigger>
                        <Avatar>
                            <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" />
                            <AvatarFallback>"SC"</AvatarFallback>
                        </Avatar>
                    </TooltipTrigger>
                    <TooltipContent class="flex items-center gap-2 p-2">
                        <Avatar>
                            <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" />
                            <AvatarFallback>"SC"</AvatarFallback>
                        </Avatar>
                        <div class="flex flex-col gap-0.5">
                            <div class="flex items-center gap-1">
                                <span class="font-semibold">"Emma Wilson"</span>
                                <Badge variant=BadgeVariant::Info size=BadgeSize::Xs>"Admin"</Badge>
                            </div>
                            <p class="opacity-80">"emma@example.com"</p>
                        </div>
                    </TooltipContent>
                </Tooltip>
            </TooltipProvider>
        </div>
    }
}

#[component]
pub fn CTooltip12() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Tooltip>
                <TooltipTrigger class="cursor-not-allowed" render=As::span()>
                    <Button variant=ButtonVariant::Outline disabled=true>"Delete Project"</Button>
                </TooltipTrigger>
                <TooltipContent>
                    <p class="text-sm">"You need admin access to delete projects"</p>
                </TooltipContent>
            </Tooltip>
        </div>
    }
}

#[component]
pub fn CTooltip13() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Tooltip>
                <TooltipTrigger class="relative cursor-pointer">
                    <Avatar>
                        <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="James Davis" />
                        <AvatarFallback>"JD"</AvatarFallback>
                    </Avatar>
                    <span class="border-background absolute right-0 bottom-0 block size-3 rounded-full border-2 bg-green-500" />
                </TooltipTrigger>
                <TooltipContent class="flex items-center gap-2 p-2">
                    <Avatar>
                        <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="James Davis" />
                        <AvatarFallback>"JD"</AvatarFallback>
                    </Avatar>
                    <div class="flex flex-col gap-0.5">
                        <span class="text-sm font-medium">"James Davis"</span>
                        <div class="flex items-center gap-1.5 opacity-80">
                            <span class="block size-1.5 shrink-0 rounded-full bg-green-500" />
                            "Online now"
                        </div>
                    </div>
                </TooltipContent>
            </Tooltip>
        </div>
    }
}

#[component]
pub fn CTooltip14() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <TooltipProvider>
                <Tooltip>
                    <TooltipTrigger class="text-muted-foreground hover:text-foreground cursor-pointer transition-colors">
                        <div class="flex items-center gap-1">
                            <Icon icon=lucide::FILE_TEXT_ICON decorative=false class="size-4" attr:aria-hidden="true" />
                            <span class="text-sm">"report-q4.pdf"</span>
                        </div>
                    </TooltipTrigger>
                    <TooltipContent class="p-3">
                        <div class="flex flex-col gap-2">
                            <div class="flex items-center gap-2">
                                <div class="bg-muted rounded-md flex size-8 shrink-0 items-center justify-center">
                                    <Icon icon=lucide::FILE_TEXT_ICON decorative=false class="text-muted-foreground size-4" attr:aria-hidden="true" />
                                </div>
                                <div class="flex flex-col gap-0.5">
                                    <span class="font-medium">"report-q4.pdf"</span>
                                    <span class="opacity-80">"2.4 MB · Uploaded 3 days ago"</span>
                                </div>
                            </div>
                            <div class="flex items-center gap-1.5">
                                <Badge variant=BadgeVariant::Info size=BadgeSize::Xs>"PDF"</Badge>
                                <Badge variant=BadgeVariant::Success size=BadgeSize::Xs>"Verified"</Badge>
                            </div>
                        </div>
                    </TooltipContent>
                </Tooltip>
            </TooltipProvider>
        </div>
    }
}

#[component]
pub fn CTooltip15() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Tooltip>
                <TooltipTrigger class="text-muted-foreground hover:text-foreground cursor-pointer transition-colors">
                    <div class="flex items-center gap-1.5 text-sm">
                        <Icon icon=lucide::TAG_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                        "3 labels"
                    </div>
                </TooltipTrigger>
                <TooltipContent class="p-3">
                    <div class="flex flex-col gap-2">
                        <span class="font-medium">"Labels"</span>
                        <div class="flex items-center gap-1.5">
                            <Badge variant=BadgeVariant::Destructive size=BadgeSize::Xs>"Bug"</Badge>
                            <Badge variant=BadgeVariant::Info size=BadgeSize::Xs>"Frontend"</Badge>
                            <Badge variant=BadgeVariant::Warning size=BadgeSize::Xs>"High Priority"</Badge>
                        </div>
                    </div>
                </TooltipContent>
            </Tooltip>
        </div>
    }
}

#[component]
pub fn CTooltip16() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Tooltip>
                <TooltipTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Icon).attr("aria-label", "Notifications")>
                    <div class="relative">
                        <Icon icon=lucide::BELL_ICON />
                        <span class="bg-destructive absolute -top-1 -right-1 block size-2 rounded-full" />
                    </div>
                </TooltipTrigger>
                <TooltipContent>
                    <div class="flex flex-col gap-1.5">
                        <p class="text-sm font-medium">"3 new notifications"</p>
                        <a href="#" class="text-xs font-medium underline underline-offset-2">"View all →"</a>
                    </div>
                </TooltipContent>
            </Tooltip>
        </div>
    }
}
