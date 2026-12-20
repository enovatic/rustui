use leptos::prelude::*;
use rustui::*;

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
