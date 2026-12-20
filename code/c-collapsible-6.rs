use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CCollapsible6() -> impl IntoView {
    view! {
        <div class="h-54 w-full max-w-xs">
            <Frame stacked=true dense=true spacing=FrameSpacing::Sm class="w-full">
                <Collapsible default_open=true>
                    <CollapsibleTrigger class="flex w-full">
                        <FrameHeader class="flex grow flex-row items-center justify-between gap-2">
                            <FrameTitle class="text-sm font-medium">"Deployment successful"</FrameTitle>
                            <Icon icon=lucide::CHEVRON_RIGHT_ICON decorative=false attr:aria-hidden="true" class="text-muted-foreground size-4 transition-transform in-aria-expanded:rotate-90" />
                        </FrameHeader>
                    </CollapsibleTrigger>
                    <CollapsibleContent>
                        <FramePanel>
                            <p class="text-muted-foreground text-xs leading-relaxed">
                                "Updated the core authentication logic and fixed a minor bug in the login flow. Improved session handling for better performance."
                            </p>
                        </FramePanel>
                    </CollapsibleContent>
                </Collapsible>
            </Frame>
        </div>
    }
}
