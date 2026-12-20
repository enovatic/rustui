use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CStepper12() -> impl IntoView {
    let current_step = RwSignal::new(1);
    view! {
        <div class="w-full max-w-md">
            <Stepper value=current_step on_value_change=move |next| current_step.set(next)>
                <StepperNav>
                    <StepperItem step=1 class="first:rounded-s-full last:rounded-e-full flex-1 overflow-hidden transition-all duration-300">
                        <StepperTrigger class="w-full flex-col items-start gap-2">
                            <StepperIndicator class="bg-border h-2 w-full rounded-none!">
                                <span class="sr-only">"1"</span>
                            </StepperIndicator>
                        </StepperTrigger>
                    </StepperItem>
                    <StepperItem step=2 class="first:rounded-s-full last:rounded-e-full flex-1 overflow-hidden transition-all duration-300">
                        <StepperTrigger class="w-full flex-col items-start gap-2">
                            <StepperIndicator class="bg-border h-2 w-full rounded-none!">
                                <span class="sr-only">"2"</span>
                            </StepperIndicator>
                        </StepperTrigger>
                    </StepperItem>
                    <StepperItem step=3 class="first:rounded-s-full last:rounded-e-full flex-1 overflow-hidden transition-all duration-300">
                        <StepperTrigger class="w-full flex-col items-start gap-2">
                            <StepperIndicator class="bg-border h-2 w-full rounded-none!">
                                <span class="sr-only">"3"</span>
                            </StepperIndicator>
                        </StepperTrigger>
                    </StepperItem>
                    <StepperItem step=4 class="first:rounded-s-full last:rounded-e-full flex-1 overflow-hidden transition-all duration-300">
                        <StepperTrigger class="w-full flex-col items-start gap-2">
                            <StepperIndicator class="bg-border h-2 w-full rounded-none!">
                                <span class="sr-only">"4"</span>
                            </StepperIndicator>
                        </StepperTrigger>
                    </StepperItem>
                </StepperNav>
                <div class="flex items-center justify-between gap-2.5 py-1">
                    <Button variant=ButtonVariant::Link on:click=move |_| current_step.set(current_step.get() - 1) class=Signal::derive(move || cn!("px-0", if current_step.get() == 1 { "pointer-events-none opacity-0" } else { "" }))>
                        <Icon icon=lucide::ARROW_LEFT_ICON class="size-4" />
                        "Back"
                    </Button>
                    <div class="text-sm font-medium">
                        <span class="text-foreground">{move || current_step.get().to_string()}</span>
                        " "
                        <span class="text-muted-foreground/60">
                            "/ "
                            {"4"}
                        </span>
                    </div>
                </div>
                <StepperPanel class="py-6 text-sm">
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
                <div class="flex items-center justify-end gap-2.5">
                    <Button variant=ButtonVariant::Outline on:click=move |_| current_step.set(current_step.get() + 1) disabled=Signal::derive(move || current_step.get() == 4)>
                        "Next"
                    </Button>
                </div>
            </Stepper>
        </div>
    }
}
