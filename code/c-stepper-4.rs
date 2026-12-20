use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CStepper4() -> impl IntoView {
    let current_step = RwSignal::new(2);
    view! {
        <Stepper value=current_step on_value_change=move |next| current_step.set(next) class="w-full max-w-md space-y-8">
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
            <div class="flex items-center justify-between gap-2.5">
                <Button variant=ButtonVariant::Outline on:click=move |_| current_step.set(current_step.get() - 1) disabled=Signal::derive(move || current_step.get() == 1)>
                    "Previous"
                </Button>
                <Button variant=ButtonVariant::Outline on:click=move |_| current_step.set(current_step.get() + 1) disabled=Signal::derive(move || current_step.get() == 4)>
                    "Next"
                </Button>
            </div>
        </Stepper>
    }
}
