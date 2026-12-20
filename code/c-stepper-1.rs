use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CStepper1() -> impl IntoView {
    view! {
        <Stepper default_value=2 class="w-full max-w-md space-y-8">
            <StepperNav>
                <StepperItem step=1>
                    <StepperTrigger>
                        <StepperIndicator>"1"</StepperIndicator>
                    </StepperTrigger>
                    <StepperSeparator class="group-data-[state=completed]/step:bg-primary" />
                </StepperItem>
                <StepperItem step=2>
                    <StepperTrigger>
                        <StepperIndicator>"2"</StepperIndicator>
                    </StepperTrigger>
                    <StepperSeparator class="group-data-[state=completed]/step:bg-primary" />
                </StepperItem>
                <StepperItem step=3>
                    <StepperTrigger>
                        <StepperIndicator>"3"</StepperIndicator>
                    </StepperTrigger>
                    <StepperSeparator class="group-data-[state=completed]/step:bg-primary" />
                </StepperItem>
                <StepperItem step=4>
                    <StepperTrigger>
                        <StepperIndicator>"4"</StepperIndicator>
                    </StepperTrigger>
                </StepperItem>
            </StepperNav>
            <StepperPanel class="text-sm">
                <StepperContent value=1 class="flex items-center justify-center">
                    "Step "
                    {"1"}
                    {" content"}
                </StepperContent>
                <StepperContent value=2 class="flex items-center justify-center">
                    "Step "
                    {"2"}
                    {" content"}
                </StepperContent>
                <StepperContent value=3 class="flex items-center justify-center">
                    "Step "
                    {"3"}
                    {" content"}
                </StepperContent>
                <StepperContent value=4 class="flex items-center justify-center">
                    "Step "
                    {"4"}
                    {" content"}
                </StepperContent>
            </StepperPanel>
        </Stepper>
    }
}
