use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAvatar2() -> impl IntoView {
    view! {
        <div class="flex items-center gap-2">
            <Avatar>
                <AvatarFallback>"AJ"</AvatarFallback>
            </Avatar>
            <Avatar>
                <AvatarFallback>
                    <Icon icon=lucide::USER_ICON decorative=false class="size-4" attr:aria-hidden="true" />
                </AvatarFallback>
            </Avatar>
        </div>
    }
}
