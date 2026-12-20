use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CDropdownMenu16() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Icon).with_class("-me-1.5").attr("aria-label", "More options")>
                <Icon icon=lucide::MORE_HORIZONTAL_ICON decorative=false attr:aria-hidden="true" />
            </DropdownMenuTrigger>
            <DropdownMenuContent align=Align::Start class="w-36">
                <DropdownMenuGroup>
                    <DropdownMenuItem>
                        <Icon icon=lucide::SETTINGS_ICON decorative=false attr:aria-hidden="true" />
                        "Settings"
                    </DropdownMenuItem>
                    <DropdownMenuItem>
                        <Icon icon=lucide::SHARE2_ICON decorative=false attr:aria-hidden="true" />
                        "Share"
                    </DropdownMenuItem>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem variant=MenuItemVariant::Destructive>
                        <Icon icon=lucide::TRASH_ICON decorative=false attr:aria-hidden="true" />
                        "Remove"
                    </DropdownMenuItem>
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
