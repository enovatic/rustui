use leptos::prelude::*;
use rustui::*;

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
