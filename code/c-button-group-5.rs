use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup5() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline>
                <Icon icon=lucide::USERS_ICON decorative=false attr:aria-hidden="true" />
                <span>"Team"</span>
            </Button>
            <ButtonGroupText class="gap-0 bg-transparent">
                <AvatarGroup>
                    <Avatar class="size-5">
                        <AvatarImage src="https://github.com/shadcn.png" alt="Shadcn" />
                        <AvatarFallback>"CN"</AvatarFallback>
                    </Avatar>
                    <Avatar class="size-5">
                        <AvatarImage src="https://github.com/maxleiter.png" alt="Max" />
                        <AvatarFallback>"ML"</AvatarFallback>
                    </Avatar>
                    <Avatar class="size-5">
                        <AvatarImage src="https://github.com/evilrabbit.png" alt="Evil Rabbit" />
                        <AvatarFallback>"ER"</AvatarFallback>
                    </Avatar>
                </AvatarGroup>
                <div class="ml-2 flex items-center gap-1">
                    <span class="size-1.5 rounded-full bg-green-500" />
                    <span class="text-muted-foreground text-xs font-medium">"3 Live"</span>
                </div>
            </ButtonGroupText>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>
                <Icon icon=lucide::PLUS_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>
                <Icon icon=lucide::CLOCK_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon)>
                    <Icon icon=lucide::MORE_HORIZONTAL_ICON decorative=false attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="w-48">
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"Team Settings"</DropdownMenuLabel>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem>
                            <Icon icon=lucide::USER_ICON decorative=false attr:aria-hidden="true" />
                            <span>"Manage members"</span>
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::SETTINGS_ICON decorative=false attr:aria-hidden="true" />
                            <span>"Team preferences"</span>
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem>
                        <Icon icon=lucide::EXTERNAL_LINK_ICON decorative=false attr:aria-hidden="true" />
                        <span>"Open dashboard"</span>
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>
    }
}
