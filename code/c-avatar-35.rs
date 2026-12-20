use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAvatar35() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Sm).with_class("rounded-full h-8 gap-1.5 pr-2.5 pl-1")>
                <Avatar class="border-background size-6 border">
                    <AvatarImage src="https://images.unsplash.com/photo-1542595913-85d69b0edbaf?w=96&h=96&dpr=2&q=80" alt="Liam Thompson" />
                    <AvatarFallback>"LT"</AvatarFallback>
                </Avatar>
                <span class="text-xs font-medium">"Liam Thompson"</span>
                <Icon icon=lucide::CHEVRONS_UP_DOWN_ICON decorative=false class="size-3.5 opacity-60" attr:aria-hidden="true" />
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-44" align=Align::Center side_offset=8.0>
                <DropdownMenuGroup>
                    <DropdownMenuLabel>"Management"</DropdownMenuLabel>
                    <DropdownMenuItem>
                        <Icon icon=lucide::USER_ICON decorative=false attr:aria-hidden="true" />
                        <span>"Profile"</span>
                    </DropdownMenuItem>
                    <DropdownMenuItem>
                        <Icon icon=lucide::SETTINGS_ICON decorative=false attr:aria-hidden="true" />
                        <span>"Settings"</span>
                    </DropdownMenuItem>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuGroup>
                    <DropdownMenuItem>
                        <Icon icon=lucide::USER_ICON decorative=false attr:aria-hidden="true" />
                        <span>"Teams"</span>
                    </DropdownMenuItem>
                    <DropdownMenuItem>
                        <Icon icon=lucide::PLUS_ICON decorative=false attr:aria-hidden="true" />
                        <span>"Invite"</span>
                    </DropdownMenuItem>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuItem variant=MenuItemVariant::Destructive>
                    <Icon icon=lucide::LOG_OUT_ICON decorative=false attr:aria-hidden="true" />
                    <span>"Log out"</span>
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
