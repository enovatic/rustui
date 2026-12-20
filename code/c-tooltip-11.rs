use leptos::prelude::*;
use rustui::*;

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
