use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CInputGroup34() -> impl IntoView {
    view! {
        <Field class="max-w-3xl">
            <InputGroup class="bg-background rounded-full h-14 border p-1.5">
                <InputGroupAddon class="border-none pl-2">
                    <DropdownMenu>
                        <DropdownMenuTrigger render=input_group_button_as(ButtonVariant::Ghost, InputGroupButtonSize::IconSm).with_class("text-muted-foreground hover:text-foreground rounded-full size-10")>
                            <Icon icon=lucide::PLUS_ICON class="size-6" />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent side=Side::Top align=Align::Start side_offset=12.0 class="w-56">
                            <DropdownMenuItem>
                                <Icon icon=lucide::PAPERCLIP_ICON />
                                <span>"Add photos & files"</span>
                            </DropdownMenuItem>
                            <DropdownMenuSeparator class="-mx-3" />
                            <DropdownMenuItem>
                                <Icon icon=lucide::IMAGE_ICON />
                                <span>"Create image"</span>
                            </DropdownMenuItem>
                            <DropdownMenuItem>
                                <Icon icon=lucide::BRAIN_ICON />
                                <span>"Thinking"</span>
                            </DropdownMenuItem>
                            <DropdownMenuItem>
                                <Icon icon=lucide::SEARCH_ICON />
                                <span>"Deep research"</span>
                            </DropdownMenuItem>
                            <DropdownMenuItem>
                                <Icon icon=lucide::SHOPPING_BAG_ICON />
                                <span>"Shopping research"</span>
                            </DropdownMenuItem>
                            <DropdownMenuSub>
                                <DropdownMenuSubTrigger>
                                    <Icon icon=lucide::SPARKLES_ICON />
                                    <span>"More"</span>
                                </DropdownMenuSubTrigger>
                                <DropdownMenuSubContent class="w-44">
                                    <DropdownMenuItem>
                                        <Icon icon=lucide::BOOK_OPEN_ICON />
                                        <span>"Study and learn"</span>
                                    </DropdownMenuItem>
                                    <DropdownMenuItem>
                                        <Icon icon=lucide::GLOBE_ICON />
                                        <span>"Web search"</span>
                                    </DropdownMenuItem>
                                    <DropdownMenuItem>
                                        <Icon icon=lucide::LAYOUT_DASHBOARD_ICON />
                                        <span>"Canvas"</span>
                                    </DropdownMenuItem>
                                    <DropdownMenuItem>
                                        <Icon icon=lucide::APP_WINDOW_ICON />
                                        <span>"Explore apps"</span>
                                    </DropdownMenuItem>
                                </DropdownMenuSubContent>
                            </DropdownMenuSub>
                        </DropdownMenuContent>
                    </DropdownMenu>
                </InputGroupAddon>
                <InputGroupInput attr:placeholder="Ask anything" class="placeholder:text-muted-foreground/70 border-none px-2 text-lg shadow-none focus-visible:ring-0" />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd class="gap-2 border-none pr-1">
                    <InputGroupButton variant=ButtonVariant::Ghost class="text-muted-foreground hover:text-foreground rounded-full size-11">
                        <Icon icon=lucide::MIC_ICON class="size-5" />
                    </InputGroupButton>
                    <InputGroupButton variant=ButtonVariant::Default class="rounded-full size-11 bg-black text-white hover:bg-black/90">
                        <Icon icon=lucide::AUDIO_LINES_ICON class="size-5" />
                    </InputGroupButton>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
