use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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
