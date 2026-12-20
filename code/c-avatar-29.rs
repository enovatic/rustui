use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[component]
pub fn CAvatar29() -> impl IntoView {
    view! {
        <div class="flex gap-2">
            <AvatarGroup>
                <Avatar>
                    <AvatarImage src="https://github.com/leerob.png" alt="@leerob" />
                    <AvatarFallback>"CN"</AvatarFallback>
                </Avatar>
                <Avatar>
                    <AvatarImage src="https://github.com/maxleiter.png" alt="@maxleiter" />
                    <AvatarFallback>"LR"</AvatarFallback>
                </Avatar>
                <Avatar>
                    <AvatarImage src="https://images.unsplash.com/photo-1485893086445-ed75865251e0?w=96&h=96&dpr=2&q=80" alt="emma@example.com" />
                    <AvatarFallback>"EW"</AvatarFallback>
                </Avatar>
                <AvatarGroupCount>"+5"</AvatarGroupCount>
            </AvatarGroup>
            <Tooltip>
                // The original nests a button in the trigger, which is itself a button: browsers split that markup.
                <TooltipTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon).with_class("rounded-full")>
                    <Icon icon=lucide::PLUS_ICON decorative=false attr:aria-hidden="true" />
                </TooltipTrigger>
                <TooltipContent>"Add user"</TooltipContent>
            </Tooltip>
        </div>
    }
}
