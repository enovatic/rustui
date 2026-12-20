use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAlert16() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Frame>
                <FramePanel class="overflow-hidden p-0!">
                    <Alert variant=AlertVariant::Destructive class="bg-destructive/5 border-0 shadow-none">
                        <Icon icon=lucide::CREDIT_CARD_ICON />
                        <AlertTitle>"Subscription Expiring"</AlertTitle>
                        <AlertAction>
                            <Button size=ButtonSize::Xs variant=ButtonVariant::Destructive>
                                "Renew Now"
                            </Button>
                        </AlertAction>
                        <AlertDescription>
                            "Your annual subscription will expire in 3 days. Renew now to avoid service interruption and data loss."
                        </AlertDescription>
                    </Alert>
                </FramePanel>
            </Frame>
        </div>
    }
}
