use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CFrame5() -> impl IntoView {
    view! {
        <Frame class="w-full" stacked=true>
            <Collapsible default_open=true class="group/collapsible">
                <CollapsibleTrigger class="w-full">
                    <FrameHeader class="flex grow flex-row items-center justify-between gap-2">
                        <FrameTitle>"Start"</FrameTitle>
                        <Icon icon=lucide::CHEVRON_RIGHT_ICON class="text-muted-foreground size-4 transition-transform duration-200 group-data-open/collapsible:rotate-90" />
                    </FrameHeader>
                </CollapsibleTrigger>
                <CollapsibleContent>
                    <FramePanel>
                        <p class="text-muted-foreground text-sm">
                            "Initialize run to answer a user question using uploaded files and the knowledge base; cite sources when relevant."
                        </p>
                    </FramePanel>
                </CollapsibleContent>
            </Collapsible>
        </Frame>
    }
}
