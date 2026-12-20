use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAlert15() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Frame>
                <FramePanel class="overflow-hidden p-0!">
                    <Alert variant=AlertVariant::Invert class="border-0 shadow-none">
                        <Icon icon=lucide::ZAP_ICON class="text-yellow-500" />
                        <AlertTitle>"Pro Feature"</AlertTitle>
                        <AlertAction>
                            <Button variant=ButtonVariant::Outline size=ButtonSize::Xs class="bg-background/10 border-border/10">
                                "Dismiss"
                            </Button>
                            <Button size=ButtonSize::Xs class="border-blue-800 bg-blue-500 text-white hover:border-blue-900 hover:bg-blue-600">
                                "Upgrade"
                            </Button>
                        </AlertAction>
                        <AlertDescription>
                            "This feature is only available for Pro users. Upgrade your plan to get access."
                        </AlertDescription>
                    </Alert>
                </FramePanel>
            </Frame>
        </div>
    }
}
