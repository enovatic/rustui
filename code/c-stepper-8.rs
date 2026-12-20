use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CStepper8() -> impl IntoView {
    view! {
        <Stepper default_value=2 indicators=StepIndicators::default().completed(|| view! {
                <Icon icon=lucide::CHECK_ICON class="size-3.5" />
            }).loading(|| view! {
                <Icon icon=lucide::LOADER_CIRCLE_ICON class="size-3.5 animate-spin" />
            }) class="w-full max-w-md space-y-8">
            <StepperNav>
                <StepperItem step=1 class="relative flex-1 items-start">
                    <StepperTrigger class="flex flex-col gap-2.5">
                        <StepperIndicator>"1"</StepperIndicator>
                        <StepperTitle>"Account"</StepperTitle>
                        <StepperDescription>"Create your account"</StepperDescription>
                    </StepperTrigger>
                    <StepperSeparator class="group-data-[state=completed]/step:bg-primary absolute inset-x-0 top-2.5 left-[calc(50%+0.875rem)] m-0 group-data-[orientation=horizontal]/stepper-nav:w-[calc(100%-2rem+0.225rem)] group-data-[orientation=horizontal]/stepper-nav:flex-none" />
                </StepperItem>
                <StepperItem step=2 class="relative flex-1 items-start">
                    <StepperTrigger class="flex flex-col gap-2.5">
                        <StepperIndicator>"2"</StepperIndicator>
                        <StepperTitle>"Profile"</StepperTitle>
                        <StepperDescription>"Set up your profile"</StepperDescription>
                    </StepperTrigger>
                    <StepperSeparator class="group-data-[state=completed]/step:bg-primary absolute inset-x-0 top-2.5 left-[calc(50%+0.875rem)] m-0 group-data-[orientation=horizontal]/stepper-nav:w-[calc(100%-2rem+0.225rem)] group-data-[orientation=horizontal]/stepper-nav:flex-none" />
                </StepperItem>
                <StepperItem step=3 class="relative flex-1 items-start">
                    <StepperTrigger class="flex flex-col gap-2.5">
                        <StepperIndicator>"3"</StepperIndicator>
                        <StepperTitle>"Complete"</StepperTitle>
                        <StepperDescription>"Review and finish"</StepperDescription>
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
                    "Complete"
                    {" content"}
                </StepperContent>
            </StepperPanel>
        </Stepper>
    }
}
