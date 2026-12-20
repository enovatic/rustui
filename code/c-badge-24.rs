use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CBadge24() -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::Outline>
            <Avatar class="size-3.5">
                <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" />
                <AvatarFallback>"AL"</AvatarFallback>
            </Avatar>
            "Alex"
            <Button variant=ButtonVariant::Ghost size=ButtonSize::Icon class="size-3 hover:bg-transparent">
                <Icon icon=lucide::XICON />
            </Button>
        </Badge>
    }
}
