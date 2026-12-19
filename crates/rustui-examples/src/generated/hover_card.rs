// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/hover-card (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CHoverCard1() -> impl IntoView {
    view! {
        <div class="flex min-h-[100px] items-center justify-center">
            <HoverCard>
                <HoverCardTrigger delay=100.0 close_delay=100.0 render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                    "Hover Me"
                </HoverCardTrigger>
                <HoverCardContent>
                    <div class="flex flex-col gap-1">
                        <h4 class="leading-none font-medium">"Hover Card"</h4>
                        <p class="text-muted-foreground">
                            "A basic hover card that appears when you hover over the trigger."
                        </p>
                    </div>
                </HoverCardContent>
            </HoverCard>
        </div>
    }
}

#[component]
pub fn CHoverCard2() -> impl IntoView {
    view! {
        <div class="grid grid-cols-3 gap-2">
            <HoverCard>
                <HoverCardTrigger delay=100.0 close_delay=100.0 render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("flex-1 capitalize")>
                    "inline start"
                </HoverCardTrigger>
                <HoverCardContent side=Side::InlineStart>
                    <div class="flex flex-col gap-1">
                        <h4 class="font-medium">"Hover Card"</h4>
                        <p class="text-muted-foreground">
                            "This hover card appears on the "
                            {"inline start"}
                            {" side of the trigger."}
                        </p>
                    </div>
                </HoverCardContent>
            </HoverCard>
            <HoverCard>
                <HoverCardTrigger delay=100.0 close_delay=100.0 render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("flex-1 capitalize")>
                    "left"
                </HoverCardTrigger>
                <HoverCardContent side=Side::Left>
                    <div class="flex flex-col gap-1">
                        <h4 class="font-medium">"Hover Card"</h4>
                        <p class="text-muted-foreground">
                            "This hover card appears on the "
                            {"left"}
                            {" side of the trigger."}
                        </p>
                    </div>
                </HoverCardContent>
            </HoverCard>
            <HoverCard>
                <HoverCardTrigger delay=100.0 close_delay=100.0 render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("flex-1 capitalize")>
                    "top"
                </HoverCardTrigger>
                <HoverCardContent side=Side::Top>
                    <div class="flex flex-col gap-1">
                        <h4 class="font-medium">"Hover Card"</h4>
                        <p class="text-muted-foreground">
                            "This hover card appears on the "
                            {"top"}
                            {" side of the trigger."}
                        </p>
                    </div>
                </HoverCardContent>
            </HoverCard>
            <HoverCard>
                <HoverCardTrigger delay=100.0 close_delay=100.0 render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("flex-1 capitalize")>
                    "bottom"
                </HoverCardTrigger>
                <HoverCardContent side=Side::Bottom>
                    <div class="flex flex-col gap-1">
                        <h4 class="font-medium">"Hover Card"</h4>
                        <p class="text-muted-foreground">
                            "This hover card appears on the "
                            {"bottom"}
                            {" side of the trigger."}
                        </p>
                    </div>
                </HoverCardContent>
            </HoverCard>
            <HoverCard>
                <HoverCardTrigger delay=100.0 close_delay=100.0 render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("flex-1 capitalize")>
                    "right"
                </HoverCardTrigger>
                <HoverCardContent side=Side::Right>
                    <div class="flex flex-col gap-1">
                        <h4 class="font-medium">"Hover Card"</h4>
                        <p class="text-muted-foreground">
                            "This hover card appears on the "
                            {"right"}
                            {" side of the trigger."}
                        </p>
                    </div>
                </HoverCardContent>
            </HoverCard>
            <HoverCard>
                <HoverCardTrigger delay=100.0 close_delay=100.0 render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("flex-1 capitalize")>
                    "inline end"
                </HoverCardTrigger>
                <HoverCardContent side=Side::InlineEnd>
                    <div class="flex flex-col gap-1">
                        <h4 class="font-medium">"Hover Card"</h4>
                        <p class="text-muted-foreground">
                            "This hover card appears on the "
                            {"inline end"}
                            {" side of the trigger."}
                        </p>
                    </div>
                </HoverCardContent>
            </HoverCard>
        </div>
    }
}

#[component]
pub fn CHoverCard3() -> impl IntoView {
    view! {
        <div class="flex min-h-[100px] items-center justify-center">
            <HoverCard>
                <HoverCardTrigger delay=100.0 close_delay=100.0 render=As::div().with_class("flex cursor-pointer items-center gap-2")>
                    <Avatar class="size-8">
                        <AvatarImage src="https://images.unsplash.com/photo-1534528741775-53994a69daeb?w=96&h=96&dpr=2&q=80" alt="Elena Soroka" />
                        <AvatarFallback>"ES"</AvatarFallback>
                    </Avatar>
                    <div>
                        <p class="text-sm font-medium hover:underline">"Elena Soroka"</p>
                        <p class="text-muted-foreground text-xs">"@e.soroka"</p>
                    </div>
                </HoverCardTrigger>
                <HoverCardContent class="w-64">
                    <div class="flex gap-2">
                        <Avatar class="size-10 shrink-0">
                            <AvatarImage src="https://images.unsplash.com/photo-1534528741775-53994a69daeb?w=96&h=96&dpr=2&q=80" alt="Elena Soroka" />
                            <AvatarFallback>"ES"</AvatarFallback>
                        </Avatar>
                        <div class="space-y-1">
                            <div>
                                <p class="text-sm font-medium hover:underline">"Elena Soroka"</p>
                                <p class="text-muted-foreground text-xs">"@e.soroka"</p>
                            </div>
                            <p class="text-foreground">"Lead Product Designer at Vibe."</p>
                            <div class="flex items-center gap-1">
                                <Icon icon=lucide::CALENDAR_ICON class="size-3.5 opacity-60" />
                                <span class="text-muted-foreground text-xs leading-none">
                                    "Joined December 2023"
                                </span>
                            </div>
                        </div>
                    </div>
                </HoverCardContent>
            </HoverCard>
        </div>
    }
}

#[component]
pub fn CHoverCard4() -> impl IntoView {
    view! {
        <div class="flex min-h-[100px] items-center justify-center">
            <HoverCard>
                <HoverCardTrigger delay=100.0 close_delay=100.0 render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                    "Instant Deployment"
                </HoverCardTrigger>
                <HoverCardContent class="w-80 p-3">
                    <div class="flex gap-2">
                        <Icon icon=lucide::ZAP_ICON decorative=false attr:aria-hidden="true" class="mt-0.5 size-4 shrink-0 text-amber-500" />
                        <div class="space-y-1">
                            <p class="font-medium">"Zero Latency Edge"</p>
                            <p class="text-muted-foreground leading-relaxed">
                                "Deploy your applications across our global edge network in seconds."
                            </p>
                        </div>
                    </div>
                </HoverCardContent>
            </HoverCard>
        </div>
    }
}

#[component]
pub fn CHoverCard5() -> impl IntoView {
    view! {
        <div class="flex min-h-[100px] items-center justify-center">
            <HoverCard>
                <HoverCardTrigger delay=100.0 close_delay=100.0 render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                    "View Image"
                </HoverCardTrigger>
                <HoverCardContent class="w-[320px] overflow-hidden p-0">
                    <img src="https://picsum.photos/1000/800?grayscale&random=1" alt="Card Image" class="aspect-video w-full object-cover" />
                    <div class="space-y-1 p-3">
                        <p class="font-medium">"Image Overview"</p>
                        <p class="text-muted-foreground leading-relaxed">
                            "Visual overview of generated landing page."
                        </p>
                    </div>
                </HoverCardContent>
            </HoverCard>
        </div>
    }
}

#[component]
pub fn CHoverCard6() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Dialog>
                <DialogTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                    "Open Dialog"
                </DialogTrigger>
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>"Hover Card Example"</DialogTitle>
                        <DialogDescription>
                            "Hover over the button below to see the hover card."
                        </DialogDescription>
                    </DialogHeader>
                    <HoverCard>
                        <HoverCardTrigger delay=100.0 close_delay=100.0 render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-fit")>
                            "Hover me"
                        </HoverCardTrigger>
                        <HoverCardContent>
                            <div class="flex flex-col gap-1">
                                <h4 class="font-medium">"Hover Card"</h4>
                                <p class="text-muted-foreground">
                                    "This hover card appears inside a dialog. Hover over the button to see it."
                                </p>
                            </div>
                        </HoverCardContent>
                    </HoverCard>
                </DialogContent>
            </Dialog>
        </div>
    }
}

#[component]
pub fn CHoverCard8() -> impl IntoView {
    let current = RwSignal::new(0);
    view! {
        <div class="flex min-h-[100px] items-center justify-center">
            <HoverCard>
                <HoverCardTrigger delay=100.0 close_delay=200.0 class="text-primary cursor-default text-sm font-medium underline decoration-dashed decoration-1 underline-offset-4">
                    "What's new?"
                </HoverCardTrigger>
                <HoverCardContent class="w-72 space-y-1 px-3 pt-3 pb-2">
                    <div class="flex items-center justify-between">
                        <div class="flex items-center gap-2">
                            <span class="font-semibold">
                                {move || if current.get() == 0 { "v3.2.0" } else if current.get() == 1 { "v3.1.4" } else if current.get() == 2 { "v3.1.0" } else { "v3.0.0" }}
                            </span>
                            <Badge variant=Signal::derive(move || if current.get() == 0 { BadgeVariant::Success } else if current.get() == 1 { BadgeVariant::Destructive } else if current.get() == 2 { BadgeVariant::Info } else { BadgeVariant::Warning }) size=BadgeSize::Xs>
                                {move || if current.get() == 0 { "Latest" } else if current.get() == 1 { "Patch" } else if current.get() == 2 { "Minor" } else { "Major" }}
                            </Badge>
                        </div>
                        <span class="text-muted-foreground">
                            {move || if current.get() == 0 { "Feb 5, 2026" } else if current.get() == 1 { "Jan 22, 2026" } else if current.get() == 2 { "Jan 10, 2026" } else { "Dec 15, 2025" }}
                        </span>
                    </div>
                    <p class="text-muted-foreground leading-relaxed">
                        {move || if current.get() == 0 { "Added real-time collaboration cursors, improved markdown editor performance, and fixed PDF export layout issues." } else if current.get() == 1 { "Resolved a memory leak in the dashboard widgets, patched a security vulnerability in file uploads." } else if current.get() == 2 { "Introduced API rate limiting dashboard, added webhook retry configuration, and new audit log filters." } else { "Complete UI redesign with new component library, migrated to edge runtime, and added multi-tenant workspace support." }}
                    </p>
                    <div class="flex items-center justify-between">
                        <div class="flex gap-1">
                            <span class=move || if current.get() == 0 { "size-1.5 rounded-full transition-colors bg-primary" } else { "size-1.5 rounded-full transition-colors bg-muted-foreground/30" } />
                            <span class=move || if current.get() == 1 { "size-1.5 rounded-full transition-colors bg-primary" } else { "size-1.5 rounded-full transition-colors bg-muted-foreground/30" } />
                            <span class=move || if current.get() == 2 { "size-1.5 rounded-full transition-colors bg-primary" } else { "size-1.5 rounded-full transition-colors bg-muted-foreground/30" } />
                            <span class=move || if current.get() == 3 { "size-1.5 rounded-full transition-colors bg-primary" } else { "size-1.5 rounded-full transition-colors bg-muted-foreground/30" } />
                        </div>
                        <div class="flex gap-0.5">
                            <Button attr:aria-label="Previous release" class="size-6" disabled=Signal::derive(move || current.get() == 0) on:click=move |_| { if current.get() > 0 { current.set(current.get() - 1); } } size=ButtonSize::Icon variant=ButtonVariant::Ghost>
                                <Icon icon=lucide::ARROW_LEFT_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                            </Button>
                            <Button attr:aria-label="Next release" class="size-6" disabled=Signal::derive(move || current.get() == 3) on:click=move |_| { if current.get() < 3 { current.set(current.get() + 1); } } size=ButtonSize::Icon variant=ButtonVariant::Ghost>
                                <Icon icon=lucide::ARROW_RIGHT_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                            </Button>
                        </div>
                    </div>
                </HoverCardContent>
            </HoverCard>
        </div>
    }
}
