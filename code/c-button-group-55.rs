use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup55() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center gap-2">
            <ButtonGroup>
                <ButtonGroupText class="border-input bg-muted/40 text-muted-foreground gap-1.5 border px-2.5 text-xs">
                    <Icon icon=lucide::CREDIT_CARD_ICON decorative=false class="size-3.5 opacity-60" attr:aria-hidden="true" />
                    <span class="text-foreground font-medium tabular-nums">"USD 12,480"</span>
                </ButtonGroupText>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Hold"</Button>
            </ButtonGroup>
            <ButtonGroup class="**:data-[slot=button]:border-r-0">
                <Button size=ButtonSize::Sm>
                    <Icon icon=lucide::CHECK_ICON decorative=false attr:aria-hidden="true" />
                    "Release"
                </Button>
                <ButtonGroupSeparator class="bg-primary/72" />
                <DropdownMenu>
                    <DropdownMenuTrigger render=button_as(ButtonVariant::Default, ButtonSize::IconSm).with_class("border-primary-foreground/20 rounded-l-none border-l").attr("aria-label", "More payout actions")>
                        <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false attr:aria-hidden="true" />
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align=Align::End side_offset=8.0 class="w-44">
                        <DropdownMenuGroup>
                            <DropdownMenuItem>
                                <Icon icon=lucide::CALENDAR_ICON decorative=false class="size-4 opacity-60" attr:aria-hidden="true" />
                                "Schedule for Friday"
                            </DropdownMenuItem>
                            <DropdownMenuItem>
                                <Icon icon=lucide::CREDIT_CARD_ICON decorative=false class="size-4 opacity-60" attr:aria-hidden="true" />
                                "Change destination"
                            </DropdownMenuItem>
                            <DropdownMenuItem>
                                <Icon icon=lucide::FILE_TEXT_ICON decorative=false class="size-4 opacity-60" attr:aria-hidden="true" />
                                "Export receipt"
                            </DropdownMenuItem>
                            <DropdownMenuSeparator />
                            <DropdownMenuItem variant=MenuItemVariant::Destructive>
                                <Icon icon=lucide::XICON decorative=false attr:aria-hidden="true" />
                                "Cancel payout"
                            </DropdownMenuItem>
                        </DropdownMenuGroup>
                    </DropdownMenuContent>
                </DropdownMenu>
            </ButtonGroup>
        </div>
    }
}
