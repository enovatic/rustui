use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CStepper11() -> impl IntoView {
    view! {
        <Stepper default_value=2 class="w-full max-w-lg space-y-8">
            <StepperNav class="mb-10 gap-5">
                <StepperItem step=1 class="relative flex-1 items-start">
                    <StepperTrigger class="flex grow flex-col items-start justify-center gap-3.5">
                        <StepperIndicator class="bg-border data-[state=active]:bg-primary data-[state=completed]:bg-primary h-1 w-full rounded-full">
                            <span class="sr-only">"1"</span>
                        </StepperIndicator>
                        <StepperTitle class="group-data-[state=inactive]/step:text-muted-foreground text-start font-semibold">
                            "User Details"
                        </StepperTitle>
                    </StepperTrigger>
                </StepperItem>
                <StepperItem step=2 class="relative flex-1 items-start">
                    <StepperTrigger class="flex grow flex-col items-start justify-center gap-3.5">
                        <StepperIndicator class="bg-border data-[state=active]:bg-primary data-[state=completed]:bg-primary h-1 w-full rounded-full">
                            <span class="sr-only">"2"</span>
                        </StepperIndicator>
                        <StepperTitle class="group-data-[state=inactive]/step:text-muted-foreground text-start font-semibold">
                            "Payment Info"
                        </StepperTitle>
                    </StepperTrigger>
                </StepperItem>
                <StepperItem step=3 class="relative flex-1 items-start">
                    <StepperTrigger class="flex grow flex-col items-start justify-center gap-3.5">
                        <StepperIndicator class="bg-border data-[state=active]:bg-primary data-[state=completed]:bg-primary h-1 w-full rounded-full">
                            <span class="sr-only">"3"</span>
                        </StepperIndicator>
                        <StepperTitle class="group-data-[state=inactive]/step:text-muted-foreground text-start font-semibold">
                            "Auth OTP"
                        </StepperTitle>
                    </StepperTrigger>
                </StepperItem>
                <StepperItem step=4 class="relative flex-1 items-start">
                    <StepperTrigger class="flex grow flex-col items-start justify-center gap-3.5">
                        <StepperIndicator class="bg-border data-[state=active]:bg-primary data-[state=completed]:bg-primary h-1 w-full rounded-full">
                            <span class="sr-only">"4"</span>
                        </StepperIndicator>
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
