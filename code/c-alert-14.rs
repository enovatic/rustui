use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAlert14() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Frame>
                <FramePanel class="overflow-hidden p-0!">
                    <Alert class="border-0 shadow-none">
                        <Icon icon=lucide::SHIELD_CHECK_ICON class="text-emerald-500" />
                        <AlertTitle>"Security Update"</AlertTitle>
                        <AlertAction>
                            <Button variant=ButtonVariant::Outline size=ButtonSize::Xs>"Dismiss"</Button>
                            <Button size=ButtonSize::Xs>"Update"</Button>
                        </AlertAction>
                        <AlertDescription>
                            "Update your password and enable 2FA to improve your account security."
                        </AlertDescription>
                    </Alert>
                </FramePanel>
            </Frame>
        </div>
    }
}
