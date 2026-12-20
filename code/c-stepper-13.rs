use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CStepper13() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Stepper class="flex flex-col items-center justify-center gap-10" default_value=2 orientation=Orientation::Vertical indicators=StepIndicators::default().completed(|| view! {
                    <Icon icon=lucide::CHECK_ICON class="size-3.5" />
                }).loading(|| view! {
                    <Icon icon=lucide::LOADER_CIRCLE_ICON class="size-3.5 animate-spin" />
                })>
                <StepperNav>
                    <StepperItem step=1 class="relative items-start not-last:flex-1">
                        <StepperTrigger class="items-start gap-2.5 pb-12 last:pb-0">
                            <StepperIndicator class="data-[state=completed]:bg-success data-[state=completed]:text-white">
                                "1"
                            </StepperIndicator>
                            <div class="mt-0.5 text-left">
                                <StepperTitle>"Account"</StepperTitle>
                                <StepperDescription>"Create your account"</StepperDescription>
                            </div>
                        </StepperTrigger>
                        <StepperSeparator class="group-data-[state=completed]/step:bg-success absolute inset-y-0 top-7 left-3 -order-1 m-0 -translate-x-1/2 group-data-[orientation=vertical]/stepper-nav:h-[calc(100%-2rem)]" />
                    </StepperItem>
                    <StepperItem step=2 class="relative items-start not-last:flex-1">
                        <StepperTrigger class="items-start gap-2.5 pb-12 last:pb-0">
                            <StepperIndicator class="data-[state=completed]:bg-success data-[state=completed]:text-white">
                                "2"
                            </StepperIndicator>
                            <div class="mt-0.5 text-left">
                                <StepperTitle>"Profile"</StepperTitle>
                                <StepperDescription>"Set up your profile"</StepperDescription>
                            </div>
                        </StepperTrigger>
                        <StepperSeparator class="group-data-[state=completed]/step:bg-success absolute inset-y-0 top-7 left-3 -order-1 m-0 -translate-x-1/2 group-data-[orientation=vertical]/stepper-nav:h-[calc(100%-2rem)]" />
                    </StepperItem>
                    <StepperItem step=3 class="relative items-start not-last:flex-1">
                        <StepperTrigger class="items-start gap-2.5 pb-12 last:pb-0">
                            <StepperIndicator class="data-[state=completed]:bg-success data-[state=completed]:text-white">
                                "3"
                            </StepperIndicator>
                            <div class="mt-0.5 text-left">
                                <StepperTitle>"Review"</StepperTitle>
                                <StepperDescription>"Confirm your details"</StepperDescription>
                            </div>
                        </StepperTrigger>
                    </StepperItem>
                </StepperNav>
                <StepperPanel class="w-56 text-center text-sm">
                    <StepperContent value=1>
                        "Account"
                        {" content"}
                    </StepperContent>
                    <StepperContent value=2>
                        "Profile"
                        {" content"}
                    </StepperContent>
                    <StepperContent value=3>
                        "Review"
                        {" content"}
                    </StepperContent>
                </StepperPanel>
            </Stepper>
        </div>
    }
}
