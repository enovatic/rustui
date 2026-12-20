use leptos::prelude::*;
use rustui::*;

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
