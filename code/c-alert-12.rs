use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAlert12() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Frame>
                <FramePanel class="overflow-hidden p-0!">
                    <Alert class="border-0 shadow-none">
                        <Icon icon=lucide::INFO_ICON class="text-destructive" />
                        <AlertTitle>"System Update"</AlertTitle>
                        <AlertDescription>
                            "A new system update is available. Please restart your application to apply the changes."
                        </AlertDescription>
                    </Alert>
                </FramePanel>
            </Frame>
        </div>
    }
}
