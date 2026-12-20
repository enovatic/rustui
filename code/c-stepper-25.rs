use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CStepper25() -> impl IntoView {
    let current = RwSignal::new(3);
    let prev_ref = NodeRef::<leptos::html::Button>::new();
    let next_ref = NodeRef::<leptos::html::Button>::new();
    view! {
        <Stepper value=current on_value_change=move |next| current.set(next) indicators=StepIndicators::default().completed(|| view! {
                <span class="bg-ring/20 text-ring flex size-4 items-center justify-center rounded-full">
                    <Icon icon=lucide::CHECK_ICON decorative=false stroke_width="3.36" class="size-2.5" attr:aria-hidden="true" />
                </span>
            }).inactive(|| view! {
                <span class=cn!("flex size-4 rounded-full", "bg-ring/20 text-ring")>
                    <svg viewBox="0 0 16 16" fill="none" aria-hidden="true" class=cn!("size-4") inner_html={r##"<circle cx="8" cy="8" r="4.5" stroke="currentColor" stroke-width="1.6" stroke-dasharray="3 1" pathLength="28" />"##} />
                </span>
            }).loading(|| view! {
                <span class=cn!("flex size-4 rounded-full", "bg-blue-500 text-white")>
                    <svg viewBox="0 0 16 16" fill="none" aria-hidden="true" class=cn!("size-4", "motion-safe:animate-spin") inner_html={r##"<circle cx="8" cy="8" r="4.5" stroke="currentColor" stroke-width="1.6" stroke-dasharray="3 1" pathLength="28" />"##} />
                </span>
            }) class="@container max-w-200" attr:aria-label="Resolution phases">
            <StepperNav>
                <StepperItem step=1 loading=true class="relative min-w-0 flex-1 items-stretch">
                    <StepperTrigger class="w-full flex-col gap-4">
                        <span class="flex flex-col items-center gap-1 px-1.75 text-center @max-lg:sr-only">
                            <span class="text-muted-foreground text-xs font-medium whitespace-nowrap uppercase">
                                "Phase "
                                {"1"}
                            </span>
                            <StepperTitle class="data-[state=active]:font-semibold">
                                "Choose Resolution"
                            </StepperTitle>
                            {move || (1 < current.get()).then(|| view! {
                                    <span class="sr-only">", completed"</span>
                            })}
                        </span>
                        <span class="bg-ring/20 mt-auto mb-2.25 flex h-1 w-full group-first/step:rounded-s-full group-last/step:rounded-e-full">
                            <span class="flex flex-1 items-center justify-center rounded-full group-data-[state=active]/step:bg-blue-500">
                                <StepperIndicator class="bg-background data-[state=active]:bg-background data-[state=completed]:bg-background size-5.5" />
                            </span>
                        </span>
                    </StepperTrigger>
                    <StepperSeparator class="bg-ring/20 pointer-events-none absolute end-0 top-0 bottom-7.25 m-0 my-auto w-[1.2px] translate-x-1/2 rotate-45 group-data-[orientation=horizontal]/stepper-nav:h-4.5 @max-lg:hidden rtl:-translate-x-1/2" />
                </StepperItem>
                <StepperItem step=2 loading=true class="relative min-w-0 flex-1 items-stretch">
                    <StepperTrigger class="w-full flex-col gap-4">
                        <span class="flex flex-col items-center gap-1 px-1.75 text-center @max-lg:sr-only">
                            <span class="text-muted-foreground text-xs font-medium whitespace-nowrap uppercase">
                                "Phase "
                                {"2"}
                            </span>
                            <StepperTitle class="data-[state=active]:font-semibold">
                                "Execute Resolution"
                            </StepperTitle>
                            {move || (2 < current.get()).then(|| view! {
                                    <span class="sr-only">", completed"</span>
                            })}
                        </span>
                        <span class="bg-ring/20 mt-auto mb-2.25 flex h-1 w-full group-first/step:rounded-s-full group-last/step:rounded-e-full">
                            <span class="flex flex-1 items-center justify-center rounded-full group-data-[state=active]/step:bg-blue-500">
                                <StepperIndicator class="bg-background data-[state=active]:bg-background data-[state=completed]:bg-background size-5.5" />
                            </span>
                        </span>
                    </StepperTrigger>
                    <StepperSeparator class="bg-ring/20 pointer-events-none absolute end-0 top-0 bottom-7.25 m-0 my-auto w-[1.2px] translate-x-1/2 rotate-45 group-data-[orientation=horizontal]/stepper-nav:h-4.5 @max-lg:hidden rtl:-translate-x-1/2" />
                </StepperItem>
                <StepperItem step=3 loading=true class="relative min-w-0 flex-1 items-stretch">
                    <StepperTrigger class="w-full flex-col gap-4">
                        <span class="flex flex-col items-center gap-1 px-1.75 text-center @max-lg:sr-only">
                            <span class="text-muted-foreground text-xs font-medium whitespace-nowrap uppercase">
                                "Phase "
                                {"3"}
                            </span>
                            <StepperTitle class="data-[state=active]:font-semibold">
                                "Verify Outcome"
                            </StepperTitle>
                            {move || (3 < current.get()).then(|| view! {
                                    <span class="sr-only">", completed"</span>
                            })}
                        </span>
                        <span class="bg-ring/20 mt-auto mb-2.25 flex h-1 w-full group-first/step:rounded-s-full group-last/step:rounded-e-full">
                            <span class="flex flex-1 items-center justify-center rounded-full group-data-[state=active]/step:bg-blue-500">
                                <StepperIndicator class="bg-background data-[state=active]:bg-background data-[state=completed]:bg-background size-5.5" />
                            </span>
                        </span>
                    </StepperTrigger>
                    <StepperSeparator class="bg-ring/20 pointer-events-none absolute end-0 top-0 bottom-7.25 m-0 my-auto w-[1.2px] translate-x-1/2 rotate-45 group-data-[orientation=horizontal]/stepper-nav:h-4.5 @max-lg:hidden rtl:-translate-x-1/2" />
                </StepperItem>
                <StepperItem step=4 loading=true class="relative min-w-0 flex-1 items-stretch">
                    <StepperTrigger tabindex=Signal::derive(move || if current.get() > 4 { Some(0) } else { None }) class="w-full flex-col gap-4">
                        <span class="flex flex-col items-center gap-1 px-1.75 text-center @max-lg:sr-only">
                            <span class="text-muted-foreground text-xs font-medium whitespace-nowrap uppercase">
                                "Phase "
                                {"4"}
                            </span>
                            <StepperTitle class="data-[state=active]:font-semibold">
                                "Resolution Summary"
                            </StepperTitle>
                            {move || (4 < current.get()).then(|| view! {
                                    <span class="sr-only">", completed"</span>
                            })}
                        </span>
                        <span class="bg-ring/20 mt-auto mb-2.25 flex h-1 w-full group-first/step:rounded-s-full group-last/step:rounded-e-full">
                            <span class="flex flex-1 items-center justify-center rounded-full group-data-[state=active]/step:bg-blue-500">
                                <StepperIndicator class="bg-background data-[state=active]:bg-background data-[state=completed]:bg-background size-5.5" />
                            </span>
                        </span>
                    </StepperTrigger>
                </StepperItem>
            </StepperNav>
            <StepperPanel class="mt-6 text-center">
                <StepperContent value=1>
                    <p class="text-sm font-medium">"Choose Resolution"</p>
                    <p class="text-muted-foreground text-sm">
                        "Compare a refund, a replacement and store credit for order #4821."
                    </p>
                </StepperContent>
                <StepperContent value=2>
                    <p class="text-sm font-medium">"Execute Resolution"</p>
                    <p class="text-muted-foreground text-sm">
                        "Issue the $129.00 refund to the original payment method."
                    </p>
                </StepperContent>
                <StepperContent value=3>
                    <p class="text-sm font-medium">"Verify Outcome"</p>
                    <p class="text-muted-foreground text-sm">
                        "Confirm the bank has settled the refund with the customer."
                    </p>
                </StepperContent>
                <StepperContent value=4>
                    <p class="text-sm font-medium">"Resolution Summary"</p>
                    <p class="text-muted-foreground text-sm">
                        "Review every action taken, then close the case."
                    </p>
                </StepperContent>
                <StepperContent value=5>
                    <p class="text-sm font-medium">"Case closed"</p>
                    <p class="text-muted-foreground text-sm">
                        "The refund is settled and every action reviewed."
                    </p>
                </StepperContent>
                <div class="mt-3 flex justify-center gap-2">
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm disabled=Signal::derive(move || current.get() == 1) on:click=move |_| {
                            let step = current.get() - 1;
                            current.set(step);
                            if step == 1 { let _ = next_ref.get_untracked().map(|el| el.focus()); }
                            if step > 4 { let _ = prev_ref.get_untracked().map(|el| el.focus()); }
                        } {..} node_ref=prev_ref>
                        "Previous"
                    </Button>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm disabled=Signal::derive(move || current.get() > 4) on:click=move |_| {
                            let step = current.get() + 1;
                            current.set(step);
                            if step == 1 { let _ = next_ref.get_untracked().map(|el| el.focus()); }
                            if step > 4 { let _ = prev_ref.get_untracked().map(|el| el.focus()); }
                        } {..} node_ref=next_ref>
                        "Next"
                    </Button>
                </div>
            </StepperPanel>
        </Stepper>
    }
}
