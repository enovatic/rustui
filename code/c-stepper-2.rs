use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CStepper2() -> impl IntoView {
    view! {
        <Stepper default_value=2 class="w-full max-w-md space-y-8">
            <StepperNav>
                <StepperItem step=1>
                    <StepperTrigger>
                        <StepperIndicator class="data-[state=active]:bg-primary data-[state=active]:text-primary-foreground data-[state=completed]:bg-green-500 data-[state=completed]:text-white data-[state=inactive]:text-gray-500">
                            "1"
                        </StepperIndicator>
                    </StepperTrigger>
                    <StepperSeparator class="group-data-[state=completed]/step:bg-green-500" />
                </StepperItem>
                <StepperItem step=2>
                    <StepperTrigger>
                        <StepperIndicator class="data-[state=active]:bg-primary data-[state=active]:text-primary-foreground data-[state=completed]:bg-green-500 data-[state=completed]:text-white data-[state=inactive]:text-gray-500">
                            "2"
                        </StepperIndicator>
                    </StepperTrigger>
                    <StepperSeparator class="group-data-[state=completed]/step:bg-green-500" />
                </StepperItem>
                <StepperItem step=3>
                    <StepperTrigger>
                        <StepperIndicator class="data-[state=active]:bg-primary data-[state=active]:text-primary-foreground data-[state=completed]:bg-green-500 data-[state=completed]:text-white data-[state=inactive]:text-gray-500">
                            "3"
                        </StepperIndicator>
                    </StepperTrigger>
                    <StepperSeparator class="group-data-[state=completed]/step:bg-green-500" />
                </StepperItem>
                <StepperItem step=4>
                    <StepperTrigger>
                        <StepperIndicator class="data-[state=active]:bg-primary data-[state=active]:text-primary-foreground data-[state=completed]:bg-green-500 data-[state=completed]:text-white data-[state=inactive]:text-gray-500">
                            "4"
                        </StepperIndicator>
                    </StepperTrigger>
                </StepperItem>
            </StepperNav>
            <StepperPanel class="text-sm">
                <StepperContent class="flex w-full items-center justify-center" value=1>
                    "Step "
                    {"1"}
                    {" content"}
                </StepperContent>
                <StepperContent class="flex w-full items-center justify-center" value=2>
                    "Step "
                    {"2"}
                    {" content"}
                </StepperContent>
                <StepperContent class="flex w-full items-center justify-center" value=3>
                    "Step "
                    {"3"}
                    {" content"}
                </StepperContent>
                <StepperContent class="flex w-full items-center justify-center" value=4>
                    "Step "
                    {"4"}
                    {" content"}
                </StepperContent>
            </StepperPanel>
        </Stepper>
    }
}
