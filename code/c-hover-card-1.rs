use leptos::prelude::*;
use rustui::*;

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
