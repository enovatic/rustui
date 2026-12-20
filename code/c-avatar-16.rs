use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CAvatar16() -> impl IntoView {
    view! {
        <div class="flex items-center gap-1.5">
            <Avatar>
                <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                <AvatarFallback>"AJ"</AvatarFallback>
            </Avatar>
            <div class="flex flex-col">
                <div class="flex items-center gap-1.5">
                    <span class="text-sm font-semibold">"Alex Johnson"</span>
                    <Badge variant=BadgeVariant::Default size=BadgeSize::Xs>"Pro"</Badge>
                </div>
                <span class="text-muted-foreground text-xs">"Founder & CEO"</span>
            </div>
        </div>
    }
}
