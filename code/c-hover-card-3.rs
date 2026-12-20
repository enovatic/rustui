use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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
