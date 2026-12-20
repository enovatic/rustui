use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAlert18() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Frame variant=FrameVariant::Ghost>
                <FramePanel class="overflow-hidden p-0!">
                    <Alert variant=AlertVariant::Info class="border-0 shadow-none">
                        <Icon icon=lucide::LIGHTBULB_ICON />
                        <AlertTitle>"New: Advanced Analytics"</AlertTitle>
                        <AlertAction>
                            <Button size=ButtonSize::Xs variant=ButtonVariant::Ghost class="text-muted-foreground hover:text-foreground -mt-1 -mr-2 size-7 p-0 hover:bg-transparent">
                                <Icon icon=lucide::XICON class="size-3.5" />
                            </Button>
                        </AlertAction>
                        <AlertDescription>
                            "We've just released a new dashboard for tracking your team's performance."
                            <Button variant=ButtonVariant::Link size=ButtonSize::Sm class="text-info h-auto p-0 underline">
                                "Explore features"
                            </Button>
                        </AlertDescription>
                    </Alert>
                </FramePanel>
            </Frame>
        </div>
    }
}
