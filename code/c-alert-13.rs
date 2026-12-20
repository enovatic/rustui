use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAlert13() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Frame stacked=true>
                <FramePanel class="p-0!">
                    <Alert variant=AlertVariant::Success class="rounded-none border-0 shadow-none">
                        <Icon icon=lucide::CIRCLE_CHECK_ICON />
                        <AlertTitle>"Deployment Successful"</AlertTitle>
                        <AlertDescription>
                            "Your application has been successfully deployed to the production environment."
                        </AlertDescription>
                    </Alert>
                </FramePanel>
                <FramePanel class="p-0!">
                    <Alert variant=AlertVariant::Warning class="rounded-none border-0 shadow-none">
                        <Icon icon=lucide::ALERT_TRIANGLE_ICON class="text-yellow-500" />
                        <AlertTitle>"Resource Limit Reached"</AlertTitle>
                        <AlertAction>
                            <Button size=ButtonSize::Xs>"Verify"</Button>
                        </AlertAction>
                        <AlertDescription>
                            "Your current plan has reached its resource limits. Consider upgrading to a higher tier."
                        </AlertDescription>
                    </Alert>
                </FramePanel>
            </Frame>
        </div>
    }
}
