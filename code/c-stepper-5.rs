use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CStepper5() -> impl IntoView {
    view! {
        <Stepper class="w-full max-w-md space-y-8" default_value=2 indicators=StepIndicators::default().completed(|| view! {
                <Icon icon=lucide::CHECK_ICON class="size-3.5" />
            }).loading(|| view! {
                <Icon icon=lucide::LOADER_CIRCLE_ICON class="size-3.5 animate-spin" />
            })>
            <StepperNav>
                <StepperItem step=1 class="relative flex-1 items-start">
                    <StepperTrigger class="flex flex-col gap-2.5">
                        <StepperIndicator>"1"</StepperIndicator>
                        <StepperTitle>"Step 1"</StepperTitle>
                    </StepperTrigger>
                    <StepperSeparator class="group-data-[state=completed]/step:bg-primary absolute inset-x-0 top-3 left-[calc(50%+0.875rem)] m-0 group-data-[orientation=horizontal]/stepper-nav:w-[calc(100%-2rem+0.225rem)] group-data-[orientation=horizontal]/stepper-nav:flex-none" />
                </StepperItem>
                <StepperItem step=2 class="relative flex-1 items-start">
                    <StepperTrigger class="flex flex-col gap-2.5">
                        <StepperIndicator>"2"</StepperIndicator>
                        <StepperTitle>"Step 2"</StepperTitle>
                    </StepperTrigger>
                    <StepperSeparator class="group-data-[state=completed]/step:bg-primary absolute inset-x-0 top-3 left-[calc(50%+0.875rem)] m-0 group-data-[orientation=horizontal]/stepper-nav:w-[calc(100%-2rem+0.225rem)] group-data-[orientation=horizontal]/stepper-nav:flex-none" />
                </StepperItem>
                <StepperItem step=3 class="relative flex-1 items-start">
                    <StepperTrigger class="flex flex-col gap-2.5">
                        <StepperIndicator>"3"</StepperIndicator>
                        <StepperTitle>"Step 3"</StepperTitle>
                    </StepperTrigger>
                </StepperItem>
            </StepperNav>
            <StepperPanel class="text-sm">
                <StepperContent value=1 class="flex items-center justify-center">
                    "Step "
                    {"Step 1"}
                    {" content"}
                </StepperContent>
                <StepperContent value=2 class="flex items-center justify-center">
                    "Step "
                    {"Step 2"}
                    {" content"}
                </StepperContent>
                <StepperContent value=3 class="flex items-center justify-center">
                    "Step "
                    {"Step 3"}
                    {" content"}
                </StepperContent>
            </StepperPanel>
        </Stepper>
    }
}
