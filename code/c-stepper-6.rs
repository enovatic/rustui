use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CStepper6() -> impl IntoView {
    view! {
        <Stepper default_value=2 indicators=StepIndicators::default().completed(|| view! {
                <Icon icon=lucide::CHECK_ICON class="size-3.5" />
            }).loading(|| view! {
                <Icon icon=lucide::LOADER_CIRCLE_ICON class="size-3.5 animate-spin" />
            }) class="w-full max-w-lg space-y-8">
            <StepperNav class="gap-3">
                <StepperItem step=1 class="relative flex-1 items-start">
                    <StepperTrigger class="flex grow flex-col items-start justify-center gap-3">
                        <StepperIndicator>"1"</StepperIndicator>
                        <StepperTitle class="group-data-[state=inactive]/step:text-muted-foreground text-start font-semibold">
                            "User Details"
                        </StepperTitle>
                    </StepperTrigger>
                </StepperItem>
                <StepperItem step=2 class="relative flex-1 items-start">
                    <StepperTrigger class="flex grow flex-col items-start justify-center gap-3">
                        <StepperIndicator>"2"</StepperIndicator>
                        <StepperTitle class="group-data-[state=inactive]/step:text-muted-foreground text-start font-semibold">
                            "Payment Info"
                        </StepperTitle>
                    </StepperTrigger>
                </StepperItem>
                <StepperItem step=3 class="relative flex-1 items-start">
                    <StepperTrigger class="flex grow flex-col items-start justify-center gap-3">
                        <StepperIndicator>"3"</StepperIndicator>
                        <StepperTitle class="group-data-[state=inactive]/step:text-muted-foreground text-start font-semibold">
                            "Auth OTP"
                        </StepperTitle>
                    </StepperTrigger>
                </StepperItem>
                <StepperItem step=4 class="relative flex-1 items-start">
                    <StepperTrigger class="flex grow flex-col items-start justify-center gap-3">
                        <StepperIndicator>"4"</StepperIndicator>
                        <StepperTitle class="group-data-[state=inactive]/step:text-muted-foreground text-start font-semibold">
                            "Preview Form"
                        </StepperTitle>
                    </StepperTrigger>
                </StepperItem>
            </StepperNav>
            <StepperPanel class="text-sm">
                <StepperContent value=1 class="flex items-center justify-center">
                    "User Details"
                    {" content"}
                </StepperContent>
                <StepperContent value=2 class="flex items-center justify-center">
                    "Payment Info"
                    {" content"}
                </StepperContent>
                <StepperContent value=3 class="flex items-center justify-center">
                    "Auth OTP"
                    {" content"}
                </StepperContent>
                <StepperContent value=4 class="flex items-center justify-center">
                    "Preview Form"
                    {" content"}
                </StepperContent>
            </StepperPanel>
        </Stepper>
    }
}
