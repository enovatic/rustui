use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup51() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm attr:aria-label="More options">
                <Icon icon=lucide::PLUS_ICON decorative=false attr:aria-hidden="true" />
                "New"
            </Button>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::IconSm)>
                    <Icon icon=lucide::MORE_HORIZONTAL_ICON decorative=false attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="w-40">
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"Create"</DropdownMenuLabel>
                        <DropdownMenuItem>
                            <Icon icon=lucide::USER_PLUS_ICON decorative=false attr:aria-hidden="true" />
                            "New Customer"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::SHOPPING_CART_ICON decorative=false attr:aria-hidden="true" />
                            "New Order"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::FILE_TEXT_ICON decorative=false attr:aria-hidden="true" />
                            "New Invoice"
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>
    }
}
