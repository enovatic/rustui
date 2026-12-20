use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CButtonGroup53() -> impl IntoView {
    view! {
        <div class="flex shrink-0 items-center gap-2">
            <AvatarGroup>
                <Avatar size=AvatarSize::Sm>
                    <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                    <AvatarFallback>"SC"</AvatarFallback>
                </Avatar>
                <Avatar size=AvatarSize::Sm>
                    <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                    <AvatarFallback>"AJ"</AvatarFallback>
                </Avatar>
            </AvatarGroup>
            <Separator orientation=Orientation::Vertical class="my-auto h-4" />
            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>
                <Icon icon=lucide::EYE_ICON decorative=false attr:aria-hidden="true" />
                <span class="hidden md:block">"Preview"</span>
            </Button>
            <ButtonGroup class="**:data-[slot=button]:border-r-0">
                <Button size=ButtonSize::Sm>
                    <Icon icon=lucide::SEND_ICON decorative=false attr:aria-hidden="true" />
                    "Publish"
                </Button>
                <ButtonGroupSeparator class="bg-primary/72" />
                <DropdownMenu>
                    <DropdownMenuTrigger render=button_as(ButtonVariant::Default, ButtonSize::IconSm).with_class("border-primary-foreground/20 rounded-l-none border-l").attr("aria-label", "More publish options")>
                        <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false attr:aria-hidden="true" />
                    </DropdownMenuTrigger>
                    <DropdownMenuContent side_offset=8.0 align=Align::End class="w-48">
                        <DropdownMenuGroup>
                            <DropdownMenuItem>
                                <Icon icon=lucide::CALENDAR_ICON decorative=false class="size-4 opacity-60" attr:aria-hidden="true" />
                                "Schedule for later"
                            </DropdownMenuItem>
                            <DropdownMenuItem>
                                <Icon icon=lucide::FILE_ICON decorative=false class="size-4 opacity-60" attr:aria-hidden="true" />
                                "Save as draft"
                            </DropdownMenuItem>
                        </DropdownMenuGroup>
                    </DropdownMenuContent>
                </DropdownMenu>
            </ButtonGroup>
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::IconSm).attr("aria-label", "More actions")>
                    <Icon icon=lucide::MORE_HORIZONTAL_ICON decorative=false attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent side_offset=8.0 align=Align::End class="w-40">
                    <DropdownMenuGroup>
                        <DropdownMenuItem>
                            <Icon icon=lucide::COPY_ICON decorative=false class="size-4 opacity-60" attr:aria-hidden="true" />
                            "Duplicate"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::HISTORY_ICON decorative=false class="size-4 opacity-60" attr:aria-hidden="true" />
                            "View history"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::ARCHIVE_ICON decorative=false class="size-4 opacity-60" attr:aria-hidden="true" />
                            "Archive"
                        </DropdownMenuItem>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem variant=MenuItemVariant::Destructive>
                            <Icon icon=lucide::TRASH_ICON decorative=false attr:aria-hidden="true" />
                            "Delete"
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}
