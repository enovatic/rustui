use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CDropdownMenu17() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Icon).attr("aria-label", "Notifications")>
                <Icon icon=lucide::BELL_ICON decorative=false attr:aria-hidden="true" />
            </DropdownMenuTrigger>
            <DropdownMenuContent align=Align::Start class="w-56">
                <DropdownMenuGroup>
                    <DropdownMenuLabel>"Notifications"</DropdownMenuLabel>
                    <DropdownMenuItem>
                        <span class="flex-1">"New message from Alex"</span>
                        <Icon icon=lucide::CHECK_ICON decorative=false attr:aria-hidden="true" />
                    </DropdownMenuItem>
                    <DropdownMenuItem>
                        <span class="flex-1">"Document approved"</span>
                    </DropdownMenuItem>
                    <DropdownMenuItem>
                        <span class="flex-1">"Pipeline stage updated"</span>
                    </DropdownMenuItem>
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
