use leptos::prelude::*;
use rustui::*;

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
