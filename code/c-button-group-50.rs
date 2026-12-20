use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup50() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm attr:aria-label="Filter">
                <Icon icon=lucide::FILTER_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm attr:aria-label="Sort">
                <Icon icon=lucide::ARROW_UP_DOWN_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <ButtonGroupSeparator />
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Sm).attr("aria-label", "More options")>
                    <Icon icon=lucide::MORE_HORIZONTAL_ICON decorative=false attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End side_offset=8.0>
                    <DropdownMenuGroup>
                        <DropdownMenuItem>
                            <Icon icon=lucide::COPY_ICON decorative=false attr:aria-hidden="true" />
                            "Copy link"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::SHARE2_ICON decorative=false attr:aria-hidden="true" />
                            "Share"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::DOWNLOAD_ICON decorative=false attr:aria-hidden="true" />
                            "Export"
                        </DropdownMenuItem>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem>
                            <Icon icon=lucide::SETTINGS_ICON decorative=false attr:aria-hidden="true" />
                            "Settings"
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>
    }
}
