use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CStepper14() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Stepper class="flex flex-col items-center justify-center gap-10" default_value=2 orientation=Orientation::Vertical indicators=StepIndicators::default().completed(|| view! {
                    <Icon icon=lucide::CHECK_ICON class="size-3.5" />
                }).loading(|| view! {
                    <Icon icon=lucide::LOADER_CIRCLE_ICON class="size-3.5 animate-spin" />
                })>
                <StepperNav>
                    <StepperItem step=1 loading=false>
                        <StepperTrigger>
                            <StepperIndicator class="data-[state=completed]:bg-success data-[state=completed]:text-white">
                                "1"
                            </StepperIndicator>
                        </StepperTrigger>
                        <StepperSeparator class="group-data-[state=completed]/step:bg-success" />
                    </StepperItem>
                    <StepperItem step=2 loading=true>
                        <StepperTrigger>
                            <StepperIndicator class="data-[state=completed]:bg-success data-[state=completed]:text-white">
                                "2"
                            </StepperIndicator>
                        </StepperTrigger>
                        <StepperSeparator class="group-data-[state=completed]/step:bg-success" />
                    </StepperItem>
                    <StepperItem step=3 loading=false>
                        <StepperTrigger>
                            <StepperIndicator class="data-[state=completed]:bg-success data-[state=completed]:text-white">
                                "3"
                            </StepperIndicator>
                        </StepperTrigger>
                    </StepperItem>
                </StepperNav>
                <StepperPanel class="w-56 text-center text-sm">
                    <StepperContent value=1>
                        "Step "
                        {"1"}
                        {" content"}
                    </StepperContent>
                    <StepperContent value=2>
                        "Step "
                        {"2"}
                        {" content"}
                    </StepperContent>
                    <StepperContent value=3>
                        "Step "
                        {"3"}
                        {" content"}
                    </StepperContent>
                </StepperPanel>
            </Stepper>
        </div>
    }
}
