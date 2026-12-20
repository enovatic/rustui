use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CStepper15() -> impl IntoView {
    let current = RwSignal::new(2);
    let prev_ref = NodeRef::<leptos::html::Button>::new();
    let next_ref = NodeRef::<leptos::html::Button>::new();
    view! {
        <div class="flex items-center justify-center">
            <Stepper class="flex flex-col items-center justify-center gap-10" value=current on_value_change=move |next| current.set(next) orientation=Orientation::Vertical indicators=StepIndicators::default().completed(|| view! {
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
                            </div>
                        </StepperTrigger>
                        <StepperSeparator class="group-data-[state=completed]/step:bg-success absolute inset-y-0 top-7 left-3 -order-1 m-0 -translate-x-1/2 group-data-[orientation=vertical]/stepper-nav:h-[calc(100%-2rem)]" />
                    </StepperItem>
                    <StepperItem step=3 class="relative items-start not-last:flex-1">
                        <StepperTrigger tabindex=Signal::derive(move || if current.get() > 3 { Some(0) } else { None }) class="items-start gap-2.5 pb-12 last:pb-0">
                            <StepperIndicator class="data-[state=completed]:bg-success data-[state=completed]:text-white">
                                "3"
                            </StepperIndicator>
                            <div class="mt-0.5 text-left">
                                <StepperTitle>"Review"</StepperTitle>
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
                    <StepperContent value=4>"All steps complete"</StepperContent>
                    <div class="mt-3 flex justify-center gap-2">
                        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm disabled=Signal::derive(move || current.get() == 1) on:click=move |_| {
                                let step = current.get() - 1;
                                current.set(step);
                                if step == 1 { let _ = next_ref.get_untracked().map(|el| el.focus()); }
                                if step > 3 { let _ = prev_ref.get_untracked().map(|el| el.focus()); }
                            } {..} node_ref=prev_ref>
                            "Previous"
                        </Button>
                        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm disabled=Signal::derive(move || current.get() > 3) on:click=move |_| {
                                let step = current.get() + 1;
                                current.set(step);
                                if step == 1 { let _ = next_ref.get_untracked().map(|el| el.focus()); }
                                if step > 3 { let _ = prev_ref.get_untracked().map(|el| el.focus()); }
                            } {..} node_ref=next_ref>
                            "Next"
                        </Button>
                    </div>
                </StepperPanel>
            </Stepper>
        </div>
    }
}
