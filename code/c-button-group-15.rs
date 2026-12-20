use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup15() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline>
                <Icon icon=lucide::STAR_ICON decorative=false attr:aria-hidden="true" />
                <span>"Star"</span>
                <Badge variant=BadgeVariant::Secondary>"2.4k"</Badge>
            </Button>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon)>
                    <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false attr:aria-hidden="true" />
                    <span class="sr-only">"Toggle dropdown"</span>
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="min-w-40">
                    <DropdownMenuItem>
                        <Icon icon=lucide::EYE_ICON decorative=false attr:aria-hidden="true" />
                        "Watch"
                    </DropdownMenuItem>
                    <DropdownMenuItem>
                        <Icon icon=lucide::GIT_FORK_ICON decorative=false attr:aria-hidden="true" />
                        "Fork"
                    </DropdownMenuItem>
                    <DropdownMenuItem>
                        <Icon icon=lucide::LIST_PLUS_ICON decorative=false attr:aria-hidden="true" />
                        "Add to list"
                    </DropdownMenuItem>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem>
                        <Icon icon=lucide::SHARE2_ICON decorative=false attr:aria-hidden="true" />
                        "Share"
                    </DropdownMenuItem>
                    <DropdownMenuItem>
                        <Icon icon=lucide::BELL_ICON decorative=false attr:aria-hidden="true" />
                        "Notifications"
                    </DropdownMenuItem>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem>
                        <Icon icon=lucide::FLAG_ICON decorative=false attr:aria-hidden="true" />
                        "Report"
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>
    }
}
