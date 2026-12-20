use leptos::prelude::*;
use rustui::*;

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
