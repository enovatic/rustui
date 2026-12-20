use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CStepper9() -> impl IntoView {
    view! {
        <Stepper default_value=2 indicators=StepIndicators::default().completed(|| view! {
                <Icon icon=lucide::CHECK_ICON class="size-3.5" />
            }).loading(|| view! {
                <Icon icon=lucide::LOADER_CIRCLE_ICON class="size-3.5 animate-spin" />
            }) class="w-full max-w-md space-y-8">
            <StepperNav>
                <StepperItem step=1 class="relative">
                    <StepperTrigger class="flex justify-start gap-1.5">
                        <StepperIndicator>"1"</StepperIndicator>
                        <StepperTitle>"Account"</StepperTitle>
                    </StepperTrigger>
                    <StepperSeparator class="group-data-[state=completed]/step:bg-primary md:mx-2.5" />
                </StepperItem>
                <StepperItem step=2 class="relative">
                    <StepperTrigger class="flex justify-start gap-1.5">
                        <StepperIndicator>"2"</StepperIndicator>
                        <StepperTitle>"Profile"</StepperTitle>
                    </StepperTrigger>
                    <StepperSeparator class="group-data-[state=completed]/step:bg-primary md:mx-2.5" />
                </StepperItem>
                <StepperItem step=3 class="relative">
                    <StepperTrigger class="flex justify-start gap-1.5">
                        <StepperIndicator>"3"</StepperIndicator>
                        <StepperTitle>"Review"</StepperTitle>
                    </StepperTrigger>
                </StepperItem>
            </StepperNav>
            <StepperPanel class="text-sm">
                <StepperContent value=1 class="flex items-center justify-center">
                    "Account"
                    {" content"}
                </StepperContent>
                <StepperContent value=2 class="flex items-center justify-center">
                    "Profile"
                    {" content"}
                </StepperContent>
                <StepperContent value=3 class="flex items-center justify-center">
                    "Review"
                    {" content"}
                </StepperContent>
            </StepperPanel>
        </Stepper>
    }
}
