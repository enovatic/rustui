use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup18() -> impl IntoView {
    view! {
        <ButtonGroup class="**:data-[slot=button]:border-r-0">
            <Button>
                <Icon icon=lucide::PLAY_ICON decorative=false attr:aria-hidden="true" class="fill-current" />
                <span>"Execute"</span>
            </Button>
            <ButtonGroupSeparator class="bg-primary/72" />
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Default, ButtonSize::Icon).with_class("border-primary-foreground/20 rounded-l-none border-l")>
                    <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent align=Align::End class="w-40">
                    <DropdownMenuItem>"Commit & Push"</DropdownMenuItem>
                    <DropdownMenuItem>"Commit & Sync"</DropdownMenuItem>
                    <DropdownMenuItem>"Amend Last Commit"</DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>
    }
}
