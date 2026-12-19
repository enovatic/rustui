// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/avatar (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAvatar1() -> impl IntoView {
    view! {
        <Avatar>
            <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
            <AvatarFallback>"MR"</AvatarFallback>
        </Avatar>
    }
}

#[component]
pub fn CAvatar2() -> impl IntoView {
    view! {
        <div class="flex items-center gap-2">
            <Avatar>
                <AvatarFallback>"AJ"</AvatarFallback>
            </Avatar>
            <Avatar>
                <AvatarFallback>
                    <Icon icon=lucide::USER_ICON decorative=false class="size-4" attr:aria-hidden="true" />
                </AvatarFallback>
            </Avatar>
        </div>
    }
}

#[component]
pub fn CAvatar3() -> impl IntoView {
    view! {
        <div class="flex items-center gap-2">
            <Avatar size=AvatarSize::Sm>
                <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                <AvatarFallback>"AJ"</AvatarFallback>
            </Avatar>
            <Avatar>
                <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                <AvatarFallback>"AJ"</AvatarFallback>
            </Avatar>
            <Avatar size=AvatarSize::Lg>
                <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                <AvatarFallback>"AJ"</AvatarFallback>
            </Avatar>
        </div>
    }
}

#[component]
pub fn CAvatar4() -> impl IntoView {
    view! {
        <div class="flex items-center gap-2">
            <Avatar class="rounded-md after:rounded-md">
                <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" class="rounded-md" />
                <AvatarFallback>"EW"</AvatarFallback>
            </Avatar>
            <Avatar class="rounded-lg after:rounded-lg">
                <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" class="rounded-lg" />
                <AvatarFallback>"EW"</AvatarFallback>
            </Avatar>
            <Avatar class="rounded-lg after:rounded-xl">
                <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" class="rounded-xl" />
                <AvatarFallback>"EW"</AvatarFallback>
            </Avatar>
            <Avatar>
                <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" />
                <AvatarFallback>"EW"</AvatarFallback>
            </Avatar>
        </div>
    }
}

#[component]
pub fn CAvatar5() -> impl IntoView {
    view! {
        <div class="flex items-center gap-2">
            <Avatar class="size-4">
                <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                <AvatarFallback>"MR"</AvatarFallback>
            </Avatar>
            <Avatar class="size-8">
                <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                <AvatarFallback>"MR"</AvatarFallback>
            </Avatar>
            <Avatar class="size-12">
                <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                <AvatarFallback>"MR"</AvatarFallback>
            </Avatar>
            <Avatar class="size-16">
                <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                <AvatarFallback>"MR"</AvatarFallback>
            </Avatar>
        </div>
    }
}

#[component]
pub fn CAvatar6() -> impl IntoView {
    view! {
        <div class="flex items-center gap-2">
            <Avatar class="relative">
                <AvatarImage src="https://images.unsplash.com/photo-1485206412256-701ccc5b93ca?w=96&h=96&dpr=2&q=80" alt="Nick Johnson" />
                <AvatarFallback>"AJ"</AvatarFallback>
                <AvatarBadge class="bg-primary" />
            </Avatar>
            <Avatar class="relative">
                <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson (away)" />
                <AvatarFallback>"AJ"</AvatarFallback>
                <AvatarBadge class="bg-green-500" />
            </Avatar>
            <Avatar class="relative">
                <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                <AvatarFallback>"SC"</AvatarFallback>
                <AvatarBadge class="bg-yellow-500" />
            </Avatar>
            <Avatar class="relative">
                <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                <AvatarFallback>"MR"</AvatarFallback>
                <AvatarBadge class="bg-destructive" />
            </Avatar>
        </div>
    }
}

#[component]
pub fn CAvatar7() -> impl IntoView {
    view! {
        <div class="flex items-center gap-2">
            <Avatar class="relative">
                <AvatarImage src="https://images.unsplash.com/photo-1485206412256-701ccc5b93ca?w=96&h=96&dpr=2&q=80" alt="Nick Johnson" />
                <AvatarFallback>"NJ"</AvatarFallback>
                <AvatarBadge>
                    <Icon icon=lucide::PLUS_ICON decorative=false attr:aria-hidden="true" />
                </AvatarBadge>
            </Avatar>
            <Avatar class="relative">
                <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson (away)" />
                <AvatarFallback>"AJ"</AvatarFallback>
                <AvatarBadge class="bg-success">
                    <Icon icon=lucide::CHECK_ICON decorative=false attr:aria-hidden="true" />
                </AvatarBadge>
            </Avatar>
            <Avatar class="relative">
                <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                <AvatarFallback>"SC"</AvatarFallback>
                <AvatarBadge class="bg-warning">
                    <Icon icon=lucide::STAR_ICON decorative=false attr:aria-hidden="true" />
                </AvatarBadge>
            </Avatar>
            <Avatar class="relative">
                <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                <AvatarFallback>"MR"</AvatarFallback>
                <AvatarBadge class="bg-info">
                    <Icon icon=lucide::SHIELD_CHECK_ICON decorative=false attr:aria-hidden="true" />
                </AvatarBadge>
            </Avatar>
        </div>
    }
}

#[component]
pub fn CAvatar8() -> impl IntoView {
    view! {
        <div class="flex items-center gap-2">
            <Avatar class="relative">
                <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson (away)" />
                <AvatarFallback>"AJ"</AvatarFallback>
                <AvatarBadge class="top-0 right-0 bg-green-500" />
            </Avatar>
            <Avatar class="relative">
                <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                <AvatarFallback>"SC"</AvatarFallback>
                <AvatarBadge class="bg-yellow-500" />
            </Avatar>
            <Avatar class="relative">
                <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                <AvatarFallback>"MR"</AvatarFallback>
                <AvatarBadge class="bg-destructive top-0 right-auto left-0" />
            </Avatar>
            <Avatar class="relative">
                <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" />
                <AvatarFallback>"EW"</AvatarFallback>
                <AvatarBadge class="right-auto left-0 bg-blue-500" />
            </Avatar>
        </div>
    }
}

#[component]
pub fn CAvatar9() -> impl IntoView {
    view! {
        <div class="flex items-center gap-2">
            <Avatar class="rounded-md relative">
                <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson (away)" class="rounded-md" />
                <AvatarFallback>"AJ"</AvatarFallback>
                <AvatarBadge class="-top-1 -right-1 bg-green-500" />
            </Avatar>
            <Avatar class="rounded-md relative">
                <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" class="rounded-md" />
                <AvatarFallback>"SC"</AvatarFallback>
                <AvatarBadge class="-right-1 -bottom-1 bg-yellow-500" />
            </Avatar>
            <Avatar class="rounded-md relative">
                <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" class="rounded-md" />
                <AvatarFallback>"MR"</AvatarFallback>
                <AvatarBadge class="bg-destructive -top-1 right-auto bottom-auto -left-1" />
            </Avatar>
            <Avatar class="rounded-md relative">
                <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" class="rounded-md" />
                <AvatarFallback>"EW"</AvatarFallback>
                <AvatarBadge class="right-auto -bottom-1 -left-1 bg-blue-500" />
            </Avatar>
        </div>
    }
}

#[component]
pub fn CAvatar10() -> impl IntoView {
    view! {
        <AvatarGroup>
            <Avatar>
                <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson (away)" />
                <AvatarFallback>"CN"</AvatarFallback>
            </Avatar>
            <Avatar>
                <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                <AvatarFallback>"ML"</AvatarFallback>
            </Avatar>
            <Avatar>
                <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                <AvatarFallback>"ER"</AvatarFallback>
            </Avatar>
        </AvatarGroup>
    }
}

#[component]
pub fn CAvatar11() -> impl IntoView {
    view! {
        <AvatarGroup>
            <Avatar>
                <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                <AvatarFallback>"SC"</AvatarFallback>
            </Avatar>
            <Avatar>
                <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                <AvatarFallback>"MR"</AvatarFallback>
            </Avatar>
            <Avatar>
                <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" />
                <AvatarFallback>"EW"</AvatarFallback>
            </Avatar>
            <AvatarGroupCount>"+3"</AvatarGroupCount>
        </AvatarGroup>
    }
}

#[component]
pub fn CAvatar12() -> impl IntoView {
    view! {
        <AvatarGroup>
            <Avatar>
                <AvatarImage src="https://images.unsplash.com/photo-1485206412256-701ccc5b93ca?w=96&h=96&dpr=2&q=80" alt="Nick Johnson" />
                <AvatarFallback>"NJ"</AvatarFallback>
            </Avatar>
            <Avatar>
                <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson (away)" />
                <AvatarFallback>"AJ"</AvatarFallback>
            </Avatar>
            <Avatar>
                <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                <AvatarFallback>"SC"</AvatarFallback>
            </Avatar>
            <AvatarGroupCount>
                <Icon icon=lucide::PLUS_ICON decorative=false attr:aria-hidden="true" />
            </AvatarGroupCount>
        </AvatarGroup>
    }
}

#[component]
pub fn CAvatar13() -> impl IntoView {
    view! {
        <div class="flex items-center gap-3">
            <Avatar class="ring-primary ring-offset-background size-8 ring-2 ring-offset-2">
                <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                <AvatarFallback>"AJ"</AvatarFallback>
            </Avatar>
            <Avatar class="ring-destructive ring-offset-background size-8 ring-2 ring-offset-2">
                <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                <AvatarFallback>"SC"</AvatarFallback>
            </Avatar>
            <Avatar class="ring-offset-background size-8 ring-2 ring-violet-500 ring-offset-2">
                <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                <AvatarFallback>"MR"</AvatarFallback>
            </Avatar>
            <Avatar class="ring-offset-background size-8 ring-2 ring-yellow-500 ring-offset-2">
                <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" />
                <AvatarFallback>"EW"</AvatarFallback>
            </Avatar>
        </div>
    }
}

#[component]
pub fn CAvatar14() -> impl IntoView {
    view! {
        <div class="flex items-center gap-2">
            <Avatar class="after:border-primary/10">
                <AvatarFallback class="bg-primary/10 text-primary">"AB"</AvatarFallback>
            </Avatar>
            <Avatar class="after:border-destructive/10">
                <AvatarFallback class="bg-destructive/10 text-destructive">"DV"</AvatarFallback>
            </Avatar>
            <Avatar class="after:border-green-200 dark:after:border-green-600">
                <AvatarFallback class="bg-green-50 text-green-600 dark:bg-green-900">"SB"</AvatarFallback>
            </Avatar>
            <Avatar class="after:border-fuchsia-200 dark:after:border-fuchsia-600">
                <AvatarFallback class="bg-fuchsia-50 text-fuchsia-600 dark:bg-fuchsia-900">
                    "DB"
                </AvatarFallback>
            </Avatar>
        </div>
    }
}

#[component]
pub fn CAvatar15() -> impl IntoView {
    view! {
        <div class="flex items-center gap-2">
            <Avatar class="after:border-primary">
                <AvatarFallback class="bg-primary text-primary-foreground">"AB"</AvatarFallback>
            </Avatar>
            <Avatar class="after:border-destructive">
                <AvatarFallback class="bg-destructive text-white">"AB"</AvatarFallback>
            </Avatar>
            <Avatar class="after:border-green-500">
                <AvatarFallback class="bg-green-500 text-white">"AB"</AvatarFallback>
            </Avatar>
            <Avatar class="after:border-blue-500">
                <AvatarFallback class="bg-blue-500 text-white">"CB"</AvatarFallback>
            </Avatar>
        </div>
    }
}

#[component]
pub fn CAvatar16() -> impl IntoView {
    view! {
        <div class="flex items-center gap-1.5">
            <Avatar>
                <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                <AvatarFallback>"AJ"</AvatarFallback>
            </Avatar>
            <div class="flex flex-col">
                <div class="flex items-center gap-1.5">
                    <span class="text-sm font-semibold">"Alex Johnson"</span>
                    <Badge variant=BadgeVariant::Default size=BadgeSize::Xs>"Pro"</Badge>
                </div>
                <span class="text-muted-foreground text-xs">"Founder & CEO"</span>
            </div>
        </div>
    }
}

#[component]
pub fn CAvatar17() -> impl IntoView {
    view! {
        <Avatar>
            <AvatarImage src="https://github.com/shadcn.png" alt="@shadcn" class="grayscale" />
            <AvatarFallback>"CN"</AvatarFallback>
        </Avatar>
    }
}

#[component]
pub fn CAvatar18() -> impl IntoView {
    view! {
        <AvatarGroup>
            <Avatar>
                <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                <AvatarFallback>"SC"</AvatarFallback>
                <AvatarBadge class="bg-success" />
            </Avatar>
            <Avatar>
                <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                <AvatarFallback>"MR"</AvatarFallback>
            </Avatar>
            <Avatar>
                <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" />
                <AvatarFallback>"EW"</AvatarFallback>
            </Avatar>
        </AvatarGroup>
    }
}

#[component]
pub fn CAvatar19() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm class="gap-1.5">
            <Avatar class="size-5">
                <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=128&h=128&q=80" alt="@nick.bold" />
                <AvatarFallback>"CH"</AvatarFallback>
            </Avatar>
            <span class="text-xs">"@nick.bold"</span>
        </Button>
    }
}

#[component]
pub fn CAvatar20() -> impl IntoView {
    view! {
        <div class="border-border rounded-full flex items-center gap-1.5 border p-1 shadow-sm shadow-black/5">
            <AvatarGroup>
                <Avatar class="size-7">
                    <AvatarImage src="https://images.unsplash.com/photo-1542595913-85d69b0edbaf?w=96&h=96&dpr=2&q=80" alt="Liam Thompson" />
                    <AvatarFallback>"LT"</AvatarFallback>
                </Avatar>
                <Avatar class="size-7">
                    <AvatarImage src="https://images.unsplash.com/photo-1485206412256-701ccc5b93ca?w=96&h=96&dpr=2&q=80" alt="Nick Johnson" />
                    <AvatarFallback>"NJ"</AvatarFallback>
                </Avatar>
                <Avatar class="size-7">
                    <AvatarImage src="https://images.unsplash.com/photo-1620075225255-8c2051b6c015?w=96&h=96&dpr=2&q=80" alt="Maria Garcia" />
                    <AvatarFallback>"MG"</AvatarFallback>
                </Avatar>
                <Avatar class="size-7">
                    <AvatarImage src="https://github.com/leerob.png" alt="@leerob" />
                    <AvatarFallback>"CH"</AvatarFallback>
                </Avatar>
            </AvatarGroup>
            <p class="text-muted-foreground me-1.5 text-xs">
                "Trusted by "
                <span class="text-foreground font-semibold">"100K+"</span>
                " "
                {"users."}
            </p>
        </div>
    }
}

#[component]
pub fn CAvatar21() -> impl IntoView {
    view! {
        <Frame>
            <FramePanel class="flex items-center gap-2 p-2!">
                <AvatarGroup>
                    <Avatar class="size-7">
                        <AvatarImage src="https://github.com/shadcn.png" alt="@shadcn" />
                        <AvatarFallback>"CH"</AvatarFallback>
                    </Avatar>
                    <Avatar class="size-7">
                        <AvatarImage src="https://github.com/maxleiter.png" alt="@maxleiter" />
                        <AvatarFallback>"CH"</AvatarFallback>
                    </Avatar>
                    <Avatar class="size-7">
                        <AvatarImage src="https://github.com/evilrabbit.png" alt="@evilrabbit" />
                        <AvatarFallback>"CH"</AvatarFallback>
                    </Avatar>
                    <Avatar class="size-7">
                        <AvatarImage src="https://github.com/leerob.png" alt="@leerob" />
                        <AvatarFallback>"CH"</AvatarFallback>
                    </Avatar>
                </AvatarGroup>
                <p class="text-muted-foreground me-1.5 text-xs">
                    "Joined by "
                    <span class="text-foreground font-semibold">"500+"</span>
                    " "
                    {"developers."}
                </p>
            </FramePanel>
        </Frame>
    }
}

#[component]
pub fn CAvatar22() -> impl IntoView {
    view! {
        <div class="flex -space-x-2">
            <Tooltip>
                <TooltipTrigger>
                    <Avatar class="ring-background ring-2 transition-all duration-300 ease-in-out hover:z-1 hover:-translate-y-1 hover:shadow-md">
                        <AvatarImage src="https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80" alt="David Kim" />
                        <AvatarFallback class="text-xs">"DK"</AvatarFallback>
                    </Avatar>
                </TooltipTrigger>
                <TooltipContent side_offset=10.0>"David Kim"</TooltipContent>
            </Tooltip>
            <Tooltip>
                <TooltipTrigger>
                    <Avatar class="ring-background ring-2 transition-all duration-300 ease-in-out hover:z-1 hover:-translate-y-1 hover:shadow-md">
                        <AvatarImage src="https://github.com/maxleiter.png" alt="Max Leiter" />
                        <AvatarFallback class="text-xs">"ML"</AvatarFallback>
                    </Avatar>
                </TooltipTrigger>
                <TooltipContent side_offset=10.0>"Max Leiter"</TooltipContent>
            </Tooltip>
            <Tooltip>
                <TooltipTrigger>
                    <Avatar class="ring-background ring-2 transition-all duration-300 ease-in-out hover:z-1 hover:-translate-y-1 hover:shadow-md">
                        <AvatarImage src="https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80" alt="James Brown" />
                        <AvatarFallback class="text-xs">"ER"</AvatarFallback>
                    </Avatar>
                </TooltipTrigger>
                <TooltipContent side_offset=10.0>"James Brown"</TooltipContent>
            </Tooltip>
            <Tooltip>
                <TooltipTrigger>
                    <Avatar class="ring-background ring-2 transition-all duration-300 ease-in-out hover:z-1 hover:-translate-y-1 hover:shadow-md">
                        <AvatarImage src="https://github.com/pranathip.png" alt="Jenny Wilson" />
                        <AvatarFallback class="text-xs">"JW"</AvatarFallback>
                    </Avatar>
                </TooltipTrigger>
                <TooltipContent side_offset=10.0>"Jenny Wilson"</TooltipContent>
            </Tooltip>
        </div>
    }
}

#[component]
pub fn CAvatar23() -> impl IntoView {
    view! {
        <div class="group/avatars flex items-center px-2 py-4">
            <div style="--index:0;z-index:4" class="group/avatar-item translate-x-[calc(var(--index)*-8px)] transition-all duration-300 ease-in-out will-change-transform group-hover/avatars:translate-x-[calc(var(--index)*6px)]">
                <Avatar class=cn!("ring-background origin-center ring-2 transition-transform duration-300 ease-in-out", "group-hover/avatar-item:scale-110")>
                    <AvatarImage src="https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80" alt="David Kim" />
                    <AvatarFallback class="text-xs">"DK"</AvatarFallback>
                </Avatar>
            </div>
            <div style="--index:1;z-index:3" class="group/avatar-item translate-x-[calc(var(--index)*-8px)] transition-all duration-300 ease-in-out will-change-transform group-hover/avatars:translate-x-[calc(var(--index)*6px)]">
                <Avatar class=cn!("ring-background origin-center ring-2 transition-transform duration-300 ease-in-out", "group-hover/avatar-item:scale-110")>
                    <AvatarImage src="https://github.com/maxleiter.png" alt="Max Leiter" />
                    <AvatarFallback class="text-xs">"ML"</AvatarFallback>
                </Avatar>
            </div>
            <div style="--index:2;z-index:2" class="group/avatar-item translate-x-[calc(var(--index)*-8px)] transition-all duration-300 ease-in-out will-change-transform group-hover/avatars:translate-x-[calc(var(--index)*6px)]">
                <Avatar class=cn!("ring-background origin-center ring-2 transition-transform duration-300 ease-in-out", "group-hover/avatar-item:scale-110")>
                    <AvatarImage src="https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80" alt="James Brown" />
                    <AvatarFallback class="text-xs">"ER"</AvatarFallback>
                </Avatar>
            </div>
            <div style="--index:3;z-index:1" class="group/avatar-item translate-x-[calc(var(--index)*-8px)] transition-all duration-300 ease-in-out will-change-transform group-hover/avatars:translate-x-[calc(var(--index)*6px)]">
                <Avatar class=cn!("ring-background origin-center ring-2 transition-transform duration-300 ease-in-out", "group-hover/avatar-item:scale-110")>
                    <AvatarImage src="https://github.com/pranathip.png" alt="Jenny Wilson" />
                    <AvatarFallback class="text-xs">"JW"</AvatarFallback>
                </Avatar>
            </div>
        </div>
    }
}

#[component]
pub fn CAvatar24() -> impl IntoView {
    view! {
        <div class="group/avatars flex items-center px-2 py-4">
            <div style="--index:0;z-index:4" class="group/avatar-item translate-x-[calc(var(--index)*-8px)] transition-all duration-300 ease-in-out will-change-transform group-hover/avatars:translate-x-[calc(var(--index)*6px)]">
                <Tooltip>
                    <TooltipTrigger render=avatar_as(AvatarSize::Default).with_class(cn!("ring-background origin-center ring-2 transition-transform duration-300 ease-in-out", "group-hover/avatar-item:scale-110"))>
                        <AvatarImage src="https://images.unsplash.com/photo-1607990281513-2c110a25bd8c?w=96&h=96&dpr=2&q=80" alt="David Kim" />
                        <AvatarFallback class="text-xs">"DK"</AvatarFallback>
                    </TooltipTrigger>
                    <TooltipContent side_offset=10.0>"David Kim"</TooltipContent>
                </Tooltip>
            </div>
            <div style="--index:1;z-index:3" class="group/avatar-item translate-x-[calc(var(--index)*-8px)] transition-all duration-300 ease-in-out will-change-transform group-hover/avatars:translate-x-[calc(var(--index)*6px)]">
                <Tooltip>
                    <TooltipTrigger render=avatar_as(AvatarSize::Default).with_class(cn!("ring-background origin-center ring-2 transition-transform duration-300 ease-in-out", "group-hover/avatar-item:scale-110"))>
                        <AvatarImage src="https://github.com/maxleiter.png" alt="Max Leiter" />
                        <AvatarFallback class="text-xs">"ML"</AvatarFallback>
                    </TooltipTrigger>
                    <TooltipContent side_offset=10.0>"Max Leiter"</TooltipContent>
                </Tooltip>
            </div>
            <div style="--index:2;z-index:2" class="group/avatar-item translate-x-[calc(var(--index)*-8px)] transition-all duration-300 ease-in-out will-change-transform group-hover/avatars:translate-x-[calc(var(--index)*6px)]">
                <Tooltip>
                    <TooltipTrigger render=avatar_as(AvatarSize::Default).with_class(cn!("ring-background origin-center ring-2 transition-transform duration-300 ease-in-out", "group-hover/avatar-item:scale-110"))>
                        <AvatarImage src="https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80" alt="James Brown" />
                        <AvatarFallback class="text-xs">"ER"</AvatarFallback>
                    </TooltipTrigger>
                    <TooltipContent side_offset=10.0>"James Brown"</TooltipContent>
                </Tooltip>
            </div>
            <div style="--index:3;z-index:1" class="group/avatar-item translate-x-[calc(var(--index)*-8px)] transition-all duration-300 ease-in-out will-change-transform group-hover/avatars:translate-x-[calc(var(--index)*6px)]">
                <Tooltip>
                    <TooltipTrigger render=avatar_as(AvatarSize::Default).with_class(cn!("ring-background origin-center ring-2 transition-transform duration-300 ease-in-out", "group-hover/avatar-item:scale-110"))>
                        <AvatarImage src="https://github.com/pranathip.png" alt="Jenny Wilson" />
                        <AvatarFallback class="text-xs">"JW"</AvatarFallback>
                    </TooltipTrigger>
                    <TooltipContent side_offset=10.0>"Jenny Wilson"</TooltipContent>
                </Tooltip>
            </div>
        </div>
    }
}

#[component]
pub fn CAvatar25() -> impl IntoView {
    view! {
        <div class="border-border flex items-center gap-1.5 rounded-full border p-0.5 shadow-sm shadow-black/5">
            <div class="flex -space-x-1.5">
                <Avatar class="border-background size-7 border-2">
                    <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                    <AvatarFallback>"AJ"</AvatarFallback>
                </Avatar>
                <Avatar class="border-background size-7 border-2">
                    <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                    <AvatarFallback>"SC"</AvatarFallback>
                </Avatar>
                <Avatar class="border-background size-7 border-2">
                    <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                    <AvatarFallback>"MR"</AvatarFallback>
                </Avatar>
                <Avatar class="border-background size-7 border-2">
                    <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="Emma Wilson" />
                    <AvatarFallback>"EW"</AvatarFallback>
                </Avatar>
            </div>
            <p class="text-muted-foreground me-1.5 text-xs">"+3"</p>
        </div>
    }
}

#[component]
pub fn CAvatar26() -> impl IntoView {
    view! {
        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm class="rounded-full gap-1 pl-0.5">
            <Avatar class="border-background size-6 border-2">
                <AvatarImage src="https://github.com/shadcn.png" alt="@shadcn" />
                <AvatarFallback>"CH"</AvatarFallback>
            </Avatar>
            <span class="text-xs">"@shadcn"</span>
        </Button>
    }
}

#[component]
pub fn CAvatar27() -> impl IntoView {
    view! {
        <Button size=ButtonSize::Sm class="rounded-full gap-1 pl-0.5">
            <Avatar class="border-primary size-6 border">
                <AvatarImage src="https://github.com/shadcn.png" alt="@shadcn" />
                <AvatarFallback>"CH"</AvatarFallback>
            </Avatar>
            <span class="text-xs">"@shadcn"</span>
        </Button>
    }
}

#[component]
pub fn CAvatar28() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-4 text-center">
            <AvatarGroup>
                <Avatar>
                    <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="sarah@example.com" class="grayscale" />
                    <AvatarFallback>"CN"</AvatarFallback>
                </Avatar>
                <Avatar>
                    <AvatarImage src="https://github.com/maxleiter.png" alt="@maxleiter" class="grayscale" />
                    <AvatarFallback>"LR"</AvatarFallback>
                </Avatar>
                <Avatar>
                    <AvatarImage src="https://github.com/evilrabbit.png" alt="@evilrabbit" class="grayscale" />
                    <AvatarFallback>"ER"</AvatarFallback>
                </Avatar>
                <AvatarGroupCount attr:aria-label="Add collaborator">
                    <Icon icon=lucide::USER_PLUS_ICON decorative=false attr:aria-hidden="true" />
                </AvatarGroupCount>
            </AvatarGroup>
            <div class="space-y-0.5">
                <h3 class="text-sm font-medium">"No active collaborators"</h3>
                <p class="text-muted-foreground text-xs">"Invite teammates to start working together."</p>
            </div>
        </div>
    }
}

#[component]
pub fn CAvatar31() -> impl IntoView {
    view! {
        <div class="flex flex-wrap gap-4">
            <Avatar size=AvatarSize::Lg>
                <AvatarImage src="https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80" alt="Aron Thompson" />
                <AvatarFallback>"AT"</AvatarFallback>
                <span class="absolute -bottom-0.5 -left-0.5">
                    <svg viewBox="0 0 15 16" class="size-4" inner_html={r##"<path class="fill-blue-500" d="M14.5425 6.8973L13.5 5.8398C13.4273 5.76858 13.3699 5.68331 13.3312 5.58919C13.2925 5.49507 13.2734 5.39405 13.275 5.2923V3.7923C13.274 3.58681 13.2324 3.38353 13.1527 3.19414C13.0729 3.00476 12.9565 2.833 12.8101 2.68874C12.6638 2.54448 12.4904 2.43055 12.2998 2.35351C12.1093 2.27647 11.9055 2.23783 11.7 2.2398H10.2C10.0982 2.24141 9.99722 2.22228 9.9031 2.1836C9.80898 2.14492 9.72371 2.08749 9.65249 2.0148L8.60249 0.957304C8.30998 0.665106 7.91344 0.500977 7.49999 0.500977C7.08654 0.500977 6.68999 0.665106 6.39749 0.957304L5.33999 1.9998C5.26876 2.07249 5.1835 2.12992 5.08937 2.1686C4.99525 2.20728 4.89424 2.22641 4.79249 2.2248H3.29249C3.08699 2.22578 2.88371 2.26735 2.69432 2.34713C2.50494 2.4269 2.33318 2.54331 2.18892 2.68966C2.04466 2.83602 1.93073 3.00943 1.85369 3.19994C1.77665 3.39046 1.73801 3.59431 1.73999 3.7998V5.2998C1.74159 5.40155 1.72247 5.50256 1.68378 5.59669C1.6451 5.69081 1.58767 5.77608 1.51499 5.8473L0.457487 6.8973C0.165289 7.18981 0.00115967 7.58635 0.00115967 7.9998C0.00115967 8.41325 0.165289 8.80979 0.457487 9.1023L1.49999 10.1598C1.57267 10.231 1.6301 10.3163 1.66878 10.4104C1.70747 10.5045 1.72659 10.6056 1.72499 10.7073V12.2073C1.72597 12.4128 1.76754 12.6161 1.84731 12.8055C1.92709 12.9949 2.04349 13.1666 2.18985 13.3109C2.3362 13.4551 2.50961 13.5691 2.70013 13.6461C2.89064 13.7231 3.0945 13.7618 3.29999 13.7598H4.79999C4.90174 13.7582 5.00275 13.7773 5.09687 13.816C5.191 13.8547 5.27627 13.9121 5.34749 13.9848L6.40499 15.0423C6.69749 15.3345 7.09404 15.4986 7.50749 15.4986C7.92094 15.4986 8.31748 15.3345 8.60999 15.0423L9.65999 13.9998C9.73121 13.9271 9.81647 13.8697 9.9106 13.831C10.0047 13.7923 10.1057 13.7732 10.2075 13.7748H11.7075C12.1212 13.7748 12.518 13.6104 12.8106 13.3179C13.1031 13.0253 13.2675 12.6285 13.2675 12.2148V10.7148C13.2659 10.6131 13.285 10.512 13.3237 10.4179C13.3624 10.3238 13.4198 10.2385 13.4925 10.1673L14.55 9.1098C14.6953 8.96434 14.8104 8.79157 14.8887 8.60146C14.9671 8.41134 15.007 8.20761 15.0063 8.00199C15.0056 7.79638 14.9643 7.59293 14.8847 7.40334C14.8051 7.21376 14.6888 7.04178 14.5425 6.8973Z" /><path class="fill-white" d="M10.635 6.6498L6.95249 10.2498C6.90055 10.3024 6.83864 10.3441 6.77038 10.3724C6.70212 10.4007 6.62889 10.4152 6.55499 10.4148C6.48062 10.4138 6.40719 10.398 6.33896 10.3684C6.27073 10.3388 6.20905 10.2959 6.15749 10.2423L4.37999 8.4423C4.32532 8.39026 4.28169 8.32775 4.25169 8.25849C4.22169 8.18923 4.20593 8.11464 4.20536 8.03916C4.20479 7.96369 4.21941 7.88887 4.24836 7.81916C4.27731 7.74946 4.31999 7.68629 4.37387 7.63342C4.42774 7.58056 4.4917 7.53908 4.56194 7.51145C4.63218 7.48382 4.70726 7.47061 4.78271 7.4726C4.85816 7.4746 4.93244 7.49176 5.00112 7.52306C5.0698 7.55436 5.13148 7.59917 5.18249 7.6548L6.56249 9.0573L9.84749 5.8473C9.95296 5.74197 10.0959 5.6828 10.245 5.6828C10.394 5.6828 10.537 5.74197 10.6425 5.8473C10.6953 5.90016 10.737 5.963 10.7653 6.03216C10.7935 6.10132 10.8077 6.17542 10.807 6.25013C10.8063 6.32483 10.7908 6.39865 10.7612 6.46728C10.7317 6.5359 10.6888 6.59795 10.635 6.6498Z" />"##} />
                </span>
            </Avatar>
            <Avatar size=AvatarSize::Lg>
                <AvatarImage src="https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80" alt="Aron Thompson" />
                <AvatarFallback>"AT"</AvatarFallback>
                <span class="absolute -top-0.5 -left-0.5">
                    <svg viewBox="0 0 15 16" class="size-4" inner_html={r##"<path class="fill-blue-500" d="M14.5425 6.8973L13.5 5.8398C13.4273 5.76858 13.3699 5.68331 13.3312 5.58919C13.2925 5.49507 13.2734 5.39405 13.275 5.2923V3.7923C13.274 3.58681 13.2324 3.38353 13.1527 3.19414C13.0729 3.00476 12.9565 2.833 12.8101 2.68874C12.6638 2.54448 12.4904 2.43055 12.2998 2.35351C12.1093 2.27647 11.9055 2.23783 11.7 2.2398H10.2C10.0982 2.24141 9.99722 2.22228 9.9031 2.1836C9.80898 2.14492 9.72371 2.08749 9.65249 2.0148L8.60249 0.957304C8.30998 0.665106 7.91344 0.500977 7.49999 0.500977C7.08654 0.500977 6.68999 0.665106 6.39749 0.957304L5.33999 1.9998C5.26876 2.07249 5.1835 2.12992 5.08937 2.1686C4.99525 2.20728 4.89424 2.22641 4.79249 2.2248H3.29249C3.08699 2.22578 2.88371 2.26735 2.69432 2.34713C2.50494 2.4269 2.33318 2.54331 2.18892 2.68966C2.04466 2.83602 1.93073 3.00943 1.85369 3.19994C1.77665 3.39046 1.73801 3.59431 1.73999 3.7998V5.2998C1.74159 5.40155 1.72247 5.50256 1.68378 5.59669C1.6451 5.69081 1.58767 5.77608 1.51499 5.8473L0.457487 6.8973C0.165289 7.18981 0.00115967 7.58635 0.00115967 7.9998C0.00115967 8.41325 0.165289 8.80979 0.457487 9.1023L1.49999 10.1598C1.57267 10.231 1.6301 10.3163 1.66878 10.4104C1.70747 10.5045 1.72659 10.6056 1.72499 10.7073V12.2073C1.72597 12.4128 1.76754 12.6161 1.84731 12.8055C1.92709 12.9949 2.04349 13.1666 2.18985 13.3109C2.3362 13.4551 2.50961 13.5691 2.70013 13.6461C2.89064 13.7231 3.0945 13.7618 3.29999 13.7598H4.79999C4.90174 13.7582 5.00275 13.7773 5.09687 13.816C5.191 13.8547 5.27627 13.9121 5.34749 13.9848L6.40499 15.0423C6.69749 15.3345 7.09404 15.4986 7.50749 15.4986C7.92094 15.4986 8.31748 15.3345 8.60999 15.0423L9.65999 13.9998C9.73121 13.9271 9.81647 13.8697 9.9106 13.831C10.0047 13.7923 10.1057 13.7732 10.2075 13.7748H11.7075C12.1212 13.7748 12.518 13.6104 12.8106 13.3179C13.1031 13.0253 13.2675 12.6285 13.2675 12.2148V10.7148C13.2659 10.6131 13.285 10.512 13.3237 10.4179C13.3624 10.3238 13.4198 10.2385 13.4925 10.1673L14.55 9.1098C14.6953 8.96434 14.8104 8.79157 14.8887 8.60146C14.9671 8.41134 15.007 8.20761 15.0063 8.00199C15.0056 7.79638 14.9643 7.59293 14.8847 7.40334C14.8051 7.21376 14.6888 7.04178 14.5425 6.8973Z" /><path class="fill-white" d="M10.635 6.6498L6.95249 10.2498C6.90055 10.3024 6.83864 10.3441 6.77038 10.3724C6.70212 10.4007 6.62889 10.4152 6.55499 10.4148C6.48062 10.4138 6.40719 10.398 6.33896 10.3684C6.27073 10.3388 6.20905 10.2959 6.15749 10.2423L4.37999 8.4423C4.32532 8.39026 4.28169 8.32775 4.25169 8.25849C4.22169 8.18923 4.20593 8.11464 4.20536 8.03916C4.20479 7.96369 4.21941 7.88887 4.24836 7.81916C4.27731 7.74946 4.31999 7.68629 4.37387 7.63342C4.42774 7.58056 4.4917 7.53908 4.56194 7.51145C4.63218 7.48382 4.70726 7.47061 4.78271 7.4726C4.85816 7.4746 4.93244 7.49176 5.00112 7.52306C5.0698 7.55436 5.13148 7.59917 5.18249 7.6548L6.56249 9.0573L9.84749 5.8473C9.95296 5.74197 10.0959 5.6828 10.245 5.6828C10.394 5.6828 10.537 5.74197 10.6425 5.8473C10.6953 5.90016 10.737 5.963 10.7653 6.03216C10.7935 6.10132 10.8077 6.17542 10.807 6.25013C10.8063 6.32483 10.7908 6.39865 10.7612 6.46728C10.7317 6.5359 10.6888 6.59795 10.635 6.6498Z" />"##} />
                </span>
            </Avatar>
            <Avatar size=AvatarSize::Lg>
                <AvatarImage src="https://images.unsplash.com/photo-1527980965255-d3b416303d12?w=96&h=96&dpr=2&q=80" alt="Aron Thompson" />
                <AvatarFallback>"AT"</AvatarFallback>
                <span class="absolute -right-0.5 -bottom-0.5">
                    <svg viewBox="0 0 15 16" class="size-4" inner_html={r##"<path class="fill-blue-500" d="M14.5425 6.8973L13.5 5.8398C13.4273 5.76858 13.3699 5.68331 13.3312 5.58919C13.2925 5.49507 13.2734 5.39405 13.275 5.2923V3.7923C13.274 3.58681 13.2324 3.38353 13.1527 3.19414C13.0729 3.00476 12.9565 2.833 12.8101 2.68874C12.6638 2.54448 12.4904 2.43055 12.2998 2.35351C12.1093 2.27647 11.9055 2.23783 11.7 2.2398H10.2C10.0982 2.24141 9.99722 2.22228 9.9031 2.1836C9.80898 2.14492 9.72371 2.08749 9.65249 2.0148L8.60249 0.957304C8.30998 0.665106 7.91344 0.500977 7.49999 0.500977C7.08654 0.500977 6.68999 0.665106 6.39749 0.957304L5.33999 1.9998C5.26876 2.07249 5.1835 2.12992 5.08937 2.1686C4.99525 2.20728 4.89424 2.22641 4.79249 2.2248H3.29249C3.08699 2.22578 2.88371 2.26735 2.69432 2.34713C2.50494 2.4269 2.33318 2.54331 2.18892 2.68966C2.04466 2.83602 1.93073 3.00943 1.85369 3.19994C1.77665 3.39046 1.73801 3.59431 1.73999 3.7998V5.2998C1.74159 5.40155 1.72247 5.50256 1.68378 5.59669C1.6451 5.69081 1.58767 5.77608 1.51499 5.8473L0.457487 6.8973C0.165289 7.18981 0.00115967 7.58635 0.00115967 7.9998C0.00115967 8.41325 0.165289 8.80979 0.457487 9.1023L1.49999 10.1598C1.57267 10.231 1.6301 10.3163 1.66878 10.4104C1.70747 10.5045 1.72659 10.6056 1.72499 10.7073V12.2073C1.72597 12.4128 1.76754 12.6161 1.84731 12.8055C1.92709 12.9949 2.04349 13.1666 2.18985 13.3109C2.3362 13.4551 2.50961 13.5691 2.70013 13.6461C2.89064 13.7231 3.0945 13.7618 3.29999 13.7598H4.79999C4.90174 13.7582 5.00275 13.7773 5.09687 13.816C5.191 13.8547 5.27627 13.9121 5.34749 13.9848L6.40499 15.0423C6.69749 15.3345 7.09404 15.4986 7.50749 15.4986C7.92094 15.4986 8.31748 15.3345 8.60999 15.0423L9.65999 13.9998C9.73121 13.9271 9.81647 13.8697 9.9106 13.831C10.0047 13.7923 10.1057 13.7732 10.2075 13.7748H11.7075C12.1212 13.7748 12.518 13.6104 12.8106 13.3179C13.1031 13.0253 13.2675 12.6285 13.2675 12.2148V10.7148C13.2659 10.6131 13.285 10.512 13.3237 10.4179C13.3624 10.3238 13.4198 10.2385 13.4925 10.1673L14.55 9.1098C14.6953 8.96434 14.8104 8.79157 14.8887 8.60146C14.9671 8.41134 15.007 8.20761 15.0063 8.00199C15.0056 7.79638 14.9643 7.59293 14.8847 7.40334C14.8051 7.21376 14.6888 7.04178 14.5425 6.8973Z" /><path class="fill-white" d="M10.635 6.6498L6.95249 10.2498C6.90055 10.3024 6.83864 10.3441 6.77038 10.3724C6.70212 10.4007 6.62889 10.4152 6.55499 10.4148C6.48062 10.4138 6.40719 10.398 6.33896 10.3684C6.27073 10.3388 6.20905 10.2959 6.15749 10.2423L4.37999 8.4423C4.32532 8.39026 4.28169 8.32775 4.25169 8.25849C4.22169 8.18923 4.20593 8.11464 4.20536 8.03916C4.20479 7.96369 4.21941 7.88887 4.24836 7.81916C4.27731 7.74946 4.31999 7.68629 4.37387 7.63342C4.42774 7.58056 4.4917 7.53908 4.56194 7.51145C4.63218 7.48382 4.70726 7.47061 4.78271 7.4726C4.85816 7.4746 4.93244 7.49176 5.00112 7.52306C5.0698 7.55436 5.13148 7.59917 5.18249 7.6548L6.56249 9.0573L9.84749 5.8473C9.95296 5.74197 10.0959 5.6828 10.245 5.6828C10.394 5.6828 10.537 5.74197 10.6425 5.8473C10.6953 5.90016 10.737 5.963 10.7653 6.03216C10.7935 6.10132 10.8077 6.17542 10.807 6.25013C10.8063 6.32483 10.7908 6.39865 10.7612 6.46728C10.7317 6.5359 10.6888 6.59795 10.635 6.6498Z" />"##} />
                </span>
            </Avatar>
            <Avatar size=AvatarSize::Lg>
                <AvatarImage src="https://images.unsplash.com/photo-1543299750-19d1d6297053?w=96&h=96&dpr=2&q=80" alt="James Brown" />
                <AvatarFallback>"JB"</AvatarFallback>
                <span class="absolute -top-0.5 -right-0.5">
                    <svg viewBox="0 0 15 16" class="size-4" inner_html={r##"<path class="fill-blue-500" d="M14.5425 6.8973L13.5 5.8398C13.4273 5.76858 13.3699 5.68331 13.3312 5.58919C13.2925 5.49507 13.2734 5.39405 13.275 5.2923V3.7923C13.274 3.58681 13.2324 3.38353 13.1527 3.19414C13.0729 3.00476 12.9565 2.833 12.8101 2.68874C12.6638 2.54448 12.4904 2.43055 12.2998 2.35351C12.1093 2.27647 11.9055 2.23783 11.7 2.2398H10.2C10.0982 2.24141 9.99722 2.22228 9.9031 2.1836C9.80898 2.14492 9.72371 2.08749 9.65249 2.0148L8.60249 0.957304C8.30998 0.665106 7.91344 0.500977 7.49999 0.500977C7.08654 0.500977 6.68999 0.665106 6.39749 0.957304L5.33999 1.9998C5.26876 2.07249 5.1835 2.12992 5.08937 2.1686C4.99525 2.20728 4.89424 2.22641 4.79249 2.2248H3.29249C3.08699 2.22578 2.88371 2.26735 2.69432 2.34713C2.50494 2.4269 2.33318 2.54331 2.18892 2.68966C2.04466 2.83602 1.93073 3.00943 1.85369 3.19994C1.77665 3.39046 1.73801 3.59431 1.73999 3.7998V5.2998C1.74159 5.40155 1.72247 5.50256 1.68378 5.59669C1.6451 5.69081 1.58767 5.77608 1.51499 5.8473L0.457487 6.8973C0.165289 7.18981 0.00115967 7.58635 0.00115967 7.9998C0.00115967 8.41325 0.165289 8.80979 0.457487 9.1023L1.49999 10.1598C1.57267 10.231 1.6301 10.3163 1.66878 10.4104C1.70747 10.5045 1.72659 10.6056 1.72499 10.7073V12.2073C1.72597 12.4128 1.76754 12.6161 1.84731 12.8055C1.92709 12.9949 2.04349 13.1666 2.18985 13.3109C2.3362 13.4551 2.50961 13.5691 2.70013 13.6461C2.89064 13.7231 3.0945 13.7618 3.29999 13.7598H4.79999C4.90174 13.7582 5.00275 13.7773 5.09687 13.816C5.191 13.8547 5.27627 13.9121 5.34749 13.9848L6.40499 15.0423C6.69749 15.3345 7.09404 15.4986 7.50749 15.4986C7.92094 15.4986 8.31748 15.3345 8.60999 15.0423L9.65999 13.9998C9.73121 13.9271 9.81647 13.8697 9.9106 13.831C10.0047 13.7923 10.1057 13.7732 10.2075 13.7748H11.7075C12.1212 13.7748 12.518 13.6104 12.8106 13.3179C13.1031 13.0253 13.2675 12.6285 13.2675 12.2148V10.7148C13.2659 10.6131 13.285 10.512 13.3237 10.4179C13.3624 10.3238 13.4198 10.2385 13.4925 10.1673L14.55 9.1098C14.6953 8.96434 14.8104 8.79157 14.8887 8.60146C14.9671 8.41134 15.007 8.20761 15.0063 8.00199C15.0056 7.79638 14.9643 7.59293 14.8847 7.40334C14.8051 7.21376 14.6888 7.04178 14.5425 6.8973Z" /><path class="fill-white" d="M10.635 6.6498L6.95249 10.2498C6.90055 10.3024 6.83864 10.3441 6.77038 10.3724C6.70212 10.4007 6.62889 10.4152 6.55499 10.4148C6.48062 10.4138 6.40719 10.398 6.33896 10.3684C6.27073 10.3388 6.20905 10.2959 6.15749 10.2423L4.37999 8.4423C4.32532 8.39026 4.28169 8.32775 4.25169 8.25849C4.22169 8.18923 4.20593 8.11464 4.20536 8.03916C4.20479 7.96369 4.21941 7.88887 4.24836 7.81916C4.27731 7.74946 4.31999 7.68629 4.37387 7.63342C4.42774 7.58056 4.4917 7.53908 4.56194 7.51145C4.63218 7.48382 4.70726 7.47061 4.78271 7.4726C4.85816 7.4746 4.93244 7.49176 5.00112 7.52306C5.0698 7.55436 5.13148 7.59917 5.18249 7.6548L6.56249 9.0573L9.84749 5.8473C9.95296 5.74197 10.0959 5.6828 10.245 5.6828C10.394 5.6828 10.537 5.74197 10.6425 5.8473C10.6953 5.90016 10.737 5.963 10.7653 6.03216C10.7935 6.10132 10.8077 6.17542 10.807 6.25013C10.8063 6.32483 10.7908 6.39865 10.7612 6.46728C10.7317 6.5359 10.6888 6.59795 10.635 6.6498Z" />"##} />
                </span>
            </Avatar>
        </div>
    }
}

#[component]
pub fn CAvatar32() -> impl IntoView {
    view! {
        <div class="relative w-fit">
            <Avatar class="ring-offset-background animate-pulse ring-2 ring-green-500 ring-offset-2">
                <AvatarImage src="https://github.com/shadcn.png" alt="@shadcn" />
                <AvatarFallback>"CN"</AvatarFallback>
            </Avatar>
            <span class="border-background absolute -right-1 -bottom-1 size-3 rounded-full border-2 bg-green-500" />
        </div>
    }
}

#[component]
pub fn CAvatar33() -> impl IntoView {
    view! {
        <div class="group/avatar relative flex items-center justify-center">
            <div class="absolute -inset-1 animate-[spin_3s_linear_infinite] rounded-full bg-linear-to-tr from-yellow-400 via-fuchsia-500 to-violet-600 opacity-75 blur-xs transition-all duration-500 group-hover/avatar:opacity-100 group-hover/avatar:blur-sm" />
            <Avatar class="ring-background size-10 ring-2 transition-transform duration-500 group-hover/avatar:scale-95">
                <AvatarImage src="https://github.com/shadcn.png" alt="User story" />
                <AvatarFallback>"JD"</AvatarFallback>
            </Avatar>
        </div>
    }
}

#[component]
pub fn CAvatar34() -> impl IntoView {
    view! {
        <Avatar class="relative">
            <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
            <AvatarFallback>"JB"</AvatarFallback>
            <AvatarBadge class="bg-green-500" />
            <span class="border-background absolute -top-2 -right-2 flex size-5 items-center justify-center rounded-full border-2 bg-red-500 text-xs font-medium text-white">
                "3"
            </span>
        </Avatar>
    }
}

#[component]
pub fn CAvatar35() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Sm).with_class("rounded-full h-8 gap-1.5 pr-2.5 pl-1")>
                <Avatar class="border-background size-6 border">
                    <AvatarImage src="https://images.unsplash.com/photo-1542595913-85d69b0edbaf?w=96&h=96&dpr=2&q=80" alt="Liam Thompson" />
                    <AvatarFallback>"LT"</AvatarFallback>
                </Avatar>
                <span class="text-xs font-medium">"Liam Thompson"</span>
                <Icon icon=lucide::CHEVRONS_UP_DOWN_ICON decorative=false class="size-3.5 opacity-60" attr:aria-hidden="true" />
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-44" align=Align::Center side_offset=8.0>
                <DropdownMenuGroup>
                    <DropdownMenuLabel>"Management"</DropdownMenuLabel>
                    <DropdownMenuItem>
                        <Icon icon=lucide::USER_ICON decorative=false attr:aria-hidden="true" />
                        <span>"Profile"</span>
                    </DropdownMenuItem>
                    <DropdownMenuItem>
                        <Icon icon=lucide::SETTINGS_ICON decorative=false attr:aria-hidden="true" />
                        <span>"Settings"</span>
                    </DropdownMenuItem>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuGroup>
                    <DropdownMenuItem>
                        <Icon icon=lucide::USER_ICON decorative=false attr:aria-hidden="true" />
                        <span>"Teams"</span>
                    </DropdownMenuItem>
                    <DropdownMenuItem>
                        <Icon icon=lucide::PLUS_ICON decorative=false attr:aria-hidden="true" />
                        <span>"Invite"</span>
                    </DropdownMenuItem>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuItem variant=MenuItemVariant::Destructive>
                    <Icon icon=lucide::LOG_OUT_ICON decorative=false attr:aria-hidden="true" />
                    <span>"Log out"</span>
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
