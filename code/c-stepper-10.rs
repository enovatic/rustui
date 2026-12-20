use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CStepper10() -> impl IntoView {
    view! {
        <Stepper default_value=2 indicators=StepIndicators::default().completed(|| view! {
                <Icon icon=lucide::CHECK_ICON class="size-3.5" />
            }).loading(|| view! {
                <Icon icon=lucide::LOADER_CIRCLE_ICON class="size-3.5 animate-spin" />
            }) class="w-full max-w-lg space-y-8">
            <StepperNav>
                <StepperItem step=1 class="relative">
                    <StepperTrigger class="flex justify-start gap-1.5">
                        <StepperIndicator>"1"</StepperIndicator>
                        <div class="flex flex-col items-start gap-0.5">
                            <StepperTitle>"Step 1"</StepperTitle>
                            <StepperDescription>"Description"</StepperDescription>
                        </div>
                    </StepperTrigger>
                    <StepperSeparator class="md:mx-2.5" />
                </StepperItem>
                <StepperItem step=2 class="relative">
                    <StepperTrigger class="flex justify-start gap-1.5">
                        <StepperIndicator>"2"</StepperIndicator>
                        <div class="flex flex-col items-start gap-0.5">
                            <StepperTitle>"Step 2"</StepperTitle>
                            <StepperDescription>"Description"</StepperDescription>
                        </div>
                    </StepperTrigger>
                    <StepperSeparator class="md:mx-2.5" />
                </StepperItem>
                <StepperItem step=3 class="relative">
                    <StepperTrigger class="flex justify-start gap-1.5">
                        <StepperIndicator>"3"</StepperIndicator>
                        <div class="flex flex-col items-start gap-0.5">
                            <StepperTitle>"Step 3"</StepperTitle>
                            <StepperDescription>"Description"</StepperDescription>
                        </div>
                    </StepperTrigger>
                </StepperItem>
            </StepperNav>
            <StepperPanel class="text-sm">
                <StepperContent value=1 class="flex items-center justify-center">
                    "Step 1"
                    {" content"}
                </StepperContent>
                <StepperContent value=2 class="flex items-center justify-center">
                    "Step 2"
                    {" content"}
                </StepperContent>
                <StepperContent value=3 class="flex items-center justify-center">
                    "Step 3"
                    {" content"}
                </StepperContent>
            </StepperPanel>
        </Stepper>
    }
}
