use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CCollapsible8() -> impl IntoView {
    view! {
        <div class="h-54 w-full max-w-xs">
            <Frame stacked=true dense=true spacing=FrameSpacing::Sm class="w-full">
                <Collapsible default_open=true>
                    <CollapsibleTrigger class="flex w-full">
                        <FrameHeader class="flex grow flex-row items-center justify-between gap-2">
                            <div class="flex items-center gap-2">
                                <Avatar class="relative size-5">
                                    <AvatarImage src="https://github.com/shadcn.png" alt="User" />
                                    <AvatarFallback>"JD"</AvatarFallback>
                                </Avatar>
                                <span class="text-foreground text-sm font-medium">"@shadcn"</span>
                            </div>
                            <Icon icon=lucide::CHEVRON_RIGHT_ICON decorative=false attr:aria-hidden="true" class="text-muted-foreground size-4 transition-transform in-aria-expanded:rotate-90" />
                        </FrameHeader>
                    </CollapsibleTrigger>
                    <CollapsibleContent>
                        <FramePanel>
                            <div class="space-y-2.5">
                                <div class="flex items-center gap-2">
                                    <Icon icon=lucide::MESSAGE_SQUARE_ICON decorative=false attr:aria-hidden="true" class="text-muted-foreground size-3.5" />
                                    <span class="text-muted-foreground text-xs">"Last activity:"</span>
                                    <span class="text-foreground text-xs font-medium">"2 hours ago"</span>
                                </div>
                                <div class="flex items-center gap-2">
                                    <Icon icon=lucide::CLOCK_ICON decorative=false attr:aria-hidden="true" class="text-muted-foreground size-3.5" />
                                    <span class="text-muted-foreground text-xs">"Online since:"</span>
                                    <span class="text-foreground text-xs font-medium">"Today, 9:00 AM"</span>
                                </div>
                                <div class="flex items-center gap-2">
                                    <Icon icon=lucide::MAP_PIN_ICON decorative=false attr:aria-hidden="true" class="text-muted-foreground size-3.5" />
                                    <span class="text-muted-foreground text-xs">"Location:"</span>
                                    <div class="flex items-center gap-1.5">
                                        <span class="text-foreground text-xs font-medium">"Canada"</span>
                                        <img src="https://flagcdn.com/ca.svg" alt="Canada" class="size-4 shrink-0 rounded-full border object-cover" />
                                    </div>
                                </div>
                            </div>
                        </FramePanel>
                    </CollapsibleContent>
                </Collapsible>
            </Frame>
        </div>
    }
}
