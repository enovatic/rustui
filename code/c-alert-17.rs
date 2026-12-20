use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAlert17() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Frame stacked=true>
                <FramePanel class="overflow-hidden p-0!">
                    <Alert variant=AlertVariant::Success class="border-0 bg-transparent shadow-none">
                        <Icon icon=lucide::DATABASE_ICON />
                        <AlertTitle>"Database Connected"</AlertTitle>
                        <AlertDescription>
                            "All systems operational. Last sync: 2 minutes ago."
                        </AlertDescription>
                    </Alert>
                </FramePanel>
                <FramePanel class="overflow-hidden p-0!">
                    <Alert variant=AlertVariant::Warning class="border-0 bg-transparent shadow-none">
                        <Icon icon=lucide::GLOBE_ICON />
                        <AlertTitle>"API Latency Warning"</AlertTitle>
                        <AlertAction>
                            <Button size=ButtonSize::Xs variant=ButtonVariant::Outline class="h-7">
                                <Icon icon=lucide::REFRESH_CW_ICON class="mr-1 size-3" />
                                "Retry"
                            </Button>
                        </AlertAction>
                        <AlertDescription>
                            "Increased latency detected in US-East regions. Our engineers are investigating."
                        </AlertDescription>
                    </Alert>
                </FramePanel>
            </Frame>
        </div>
    }
}
