use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CDropdownMenu12() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <DropdownMenu>
                <DropdownMenuTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon)>
                    <Icon icon=lucide::ELLIPSIS_VERTICAL_ICON decorative=false attr:aria-hidden="true" />
                </DropdownMenuTrigger>
                <DropdownMenuContent class="w-48" align=Align::End>
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>"Actions"</DropdownMenuLabel>
                        <DropdownMenuItem>
                            <Icon icon=lucide::PENCIL_ICON decorative=false attr:aria-hidden="true" />
                            "Edit"
                            <DropdownMenuShortcut>"⌘E"</DropdownMenuShortcut>
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::COPY_ICON decorative=false attr:aria-hidden="true" />
                            "Duplicate"
                            <DropdownMenuShortcut>"⌘D"</DropdownMenuShortcut>
                        </DropdownMenuItem>
                        <DropdownMenuSub>
                            <DropdownMenuSubTrigger>
                                <Icon icon=lucide::ARROW_RIGHT_ICON decorative=false attr:aria-hidden="true" />
                                "Move to"
                            </DropdownMenuSubTrigger>
                            <DropdownMenuPortal>
                                <DropdownMenuSubContent>
                                    <DropdownMenuItem>
                                        <Icon icon=lucide::FOLDER_ICON decorative=false attr:aria-hidden="true" />
                                        "Projects"
                                    </DropdownMenuItem>
                                    <DropdownMenuItem>
                                        <Icon icon=lucide::ARCHIVE_ICON decorative=false attr:aria-hidden="true" />
                                        "Archive"
                                    </DropdownMenuItem>
                                    <DropdownMenuItem>
                                        <Icon icon=lucide::STAR_ICON decorative=false attr:aria-hidden="true" />
                                        "Favorites"
                                    </DropdownMenuItem>
                                </DropdownMenuSubContent>
                            </DropdownMenuPortal>
                        </DropdownMenuSub>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuGroup>
                        <DropdownMenuItem>
                            <Icon icon=lucide::SHARE2_ICON decorative=false attr:aria-hidden="true" />
                            "Share"
                        </DropdownMenuItem>
                        <DropdownMenuItem>
                            <Icon icon=lucide::LINK_ICON decorative=false attr:aria-hidden="true" />
                            "Copy Link"
                        </DropdownMenuItem>
                    </DropdownMenuGroup>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem variant=MenuItemVariant::Destructive>
                        <Icon icon=lucide::TRASH_ICON decorative=false attr:aria-hidden="true" />
                        "Delete"
                        <DropdownMenuShortcut>"⌘⌫"</DropdownMenuShortcut>
                    </DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}
