use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup7() -> impl IntoView {
    view! {
        <ButtonGroup>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("gap-2")>
                    <Icon icon=lucide::GIT_MERGE_ICON decorative=false attr:aria-hidden="true" />
                    <span>"main"</span>
                    <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false attr:aria-hidden="true" class="size-3.5 opacity-60" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::Start class="w-48">
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"Switch Branch"</DropdownMenuLabel>
                        <DropdownMenuItem>
                            <Icon icon=lucide::GIT_BRANCH_ICON decorative=false attr:aria-hidden="true" />
                            <span>"main"</span>
                            <Icon icon=lucide::CHECK_ICON decorative=false attr:aria-hidden="true" class="text-primary ml-auto size-3.5" />
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::GIT_BRANCH_ICON decorative=false attr:aria-hidden="true" />
                            <span>"develop"</span>
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::GIT_BRANCH_ICON decorative=false attr:aria-hidden="true" />
                            <span>"feature/auth"</span>
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
            <ButtonGroupText class="bg-transparent">
                <div class="size-1.5 animate-pulse rounded-full bg-green-600" />
                <span>"Production"</span>
            </ButtonGroupText>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>
                <Icon icon=lucide::REFRESH_CW_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Icon>
                <Icon icon=lucide::EXTERNAL_LINK_ICON decorative=false attr:aria-hidden="true" />
            </Button>
        </ButtonGroup>
    }
}
