use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CStepper3() -> impl IntoView {
    view! {
        <Stepper class="w-full max-w-md" default_value=2 indicators=StepIndicators::default().completed(|| view! {
                <Icon icon=lucide::CHECK_ICON class="size-3.5" />
            }).loading(|| view! {
                <Icon icon=lucide::LOADER_CIRCLE_ICON class="size-3.5 animate-spin" />
            })>
            <StepperNav class="mb-5">
                <StepperItem step=1 loading=false>
                    <StepperTrigger>
                        <StepperIndicator class="data-[state=active]:text-primary-foreground data-[state=active]:bg-primary data-[state=active]:border-primary data-[state=inactive]:border-muted size-5 border-2 data-[state=completed]:border-green-500 data-[state=completed]:bg-green-500 data-[state=completed]:text-white">
                            <span class="bg-primary-foreground hidden size-1.5 rounded-full group-data-[state=active]/step:block" />
                        </StepperIndicator>
                    </StepperTrigger>
                    <StepperSeparator class="group-data-[state=completed]/step:bg-green-500" />
                </StepperItem>
                <StepperItem step=2 loading=true>
                    <StepperTrigger>
                        <StepperIndicator class="data-[state=active]:text-primary-foreground data-[state=active]:bg-primary data-[state=active]:border-primary data-[state=inactive]:border-muted size-5 border-2 data-[state=completed]:border-green-500 data-[state=completed]:bg-green-500 data-[state=completed]:text-white">
                            <span class="bg-primary-foreground hidden size-1.5 rounded-full group-data-[state=active]/step:block" />
                        </StepperIndicator>
                    </StepperTrigger>
                    <StepperSeparator class="group-data-[state=completed]/step:bg-green-500" />
                </StepperItem>
                <StepperItem step=3 loading=false>
                    <StepperTrigger>
                        <StepperIndicator class="data-[state=active]:text-primary-foreground data-[state=active]:bg-primary data-[state=active]:border-primary data-[state=inactive]:border-muted size-5 border-2 data-[state=completed]:border-green-500 data-[state=completed]:bg-green-500 data-[state=completed]:text-white">
                            <span class="bg-primary-foreground hidden size-1.5 rounded-full group-data-[state=active]/step:block" />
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
            </StepperPanel>
        </Stepper>
    }
}
