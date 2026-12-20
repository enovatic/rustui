use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup39() -> impl IntoView {
    view! {
        <ButtonGroup class="**:data-[slot=button]:border-x-0">
            <Button variant=ButtonVariant::Default>"Save"</Button>
            <ButtonGroupSeparator class="bg-primary-foreground/10" />
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Default, ButtonSize::Icon).attr("aria-label", "More options")>
                    <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="w-40">
                    <DropdownMenuItem>"Save and publish"</DropdownMenuItem>
                    <DropdownMenuItem>"Save as draft"</DropdownMenuItem>
                    <DropdownMenuItem>"Save and exit"</DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>
    }
}
