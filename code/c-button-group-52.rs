use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup52() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm attr:aria-label="Refresh">
                <Icon icon=lucide::REFRESH_CW_ICON decorative=false attr:aria-hidden="true" />
            </Button>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>
                <Icon icon=lucide::SHARE2_ICON decorative=false attr:aria-hidden="true" />
                "Share"
            </Button>
            <ButtonGroupSeparator />
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Sm).attr("aria-label", "More options")>
                    <Icon icon=lucide::MORE_HORIZONTAL_ICON decorative=false attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="w-44" side_offset=9.0>
                    <DropdownMenuGroup>
                        <DropdownMenuItem>
                            <Icon icon=lucide::PENCIL_ICON decorative=false attr:aria-hidden="true" />
                            "Edit dashboard"
                        </DropdownMenuItem>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem>
                            <Icon icon=lucide::FILE_TEXT_ICON decorative=false attr:aria-hidden="true" />
                            "Export CSV"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::IMAGE_ICON decorative=false attr:aria-hidden="true" />
                            "Export PNG"
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>
    }
}
