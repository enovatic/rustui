use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CStepper29() -> impl IntoView {
    let current = RwSignal::new(3);
    let prev_ref = NodeRef::<leptos::html::Button>::new();
    let next_ref = NodeRef::<leptos::html::Button>::new();
    let row_ref = NodeRef::<leptos::html::Div>::new();
    keep_tab_in_view(row_ref, current);
    view! {
        <Stepper value=current on_value_change=move |next| current.set(next) indicators=StepIndicators::default().completed(|| view! {
                <Icon icon=lucide::CHECK_ICON decorative=false stroke_width="3.36" class="size-2.5 stroke-[3.36]" attr:aria-hidden="true" />
            }).inactive(|| view! {
                <svg viewBox="0 0 16 16" fill="none" aria-hidden="true" class=cn!("size-4") inner_html={r##"<circle cx="8" cy="8" r="4.5" stroke="currentColor" stroke-width="1.6" stroke-dasharray="3 1" pathLength="28" />"##} />
            }).loading(|| view! {
                <svg viewBox="0 0 16 16" fill="none" aria-hidden="true" class=cn!("size-4", "motion-safe:animate-spin") inner_html={r##"<circle cx="8" cy="8" r="4.5" stroke="currentColor" stroke-width="1.6" stroke-dasharray="3 1" pathLength="28" />"##} />
            }) class="flex max-w-200 flex-col gap-6" attr:aria-label="New hire onboarding">
            <div class="@container relative -mx-1 -my-2 overflow-x-auto p-2" node_ref=row_ref>
                <StepperNav class="min-w-max gap-1">
                    <StepperItem step=1 loading=true class="gap-1.5">
                        <StepperTrigger class="-m-1 gap-1.5 p-1">
                            <StepperIndicator class="bg-ring/20 text-ring/50 size-4 data-[state=active]:bg-blue-500 data-[state=active]:text-white data-[state=completed]:bg-blue-500 data-[state=completed]:text-white" />
                            <StepperTitle class="data-[state=inactive]:text-muted-foreground whitespace-nowrap @max-2xl:not-data-[state=active]:sr-only">
                                "Registration"
                            </StepperTitle>
                            {move || (1 < current.get()).then(|| view! {
                                    <span class="sr-only">", completed"</span>
                            })}
                        </StepperTrigger>
                        <StepperSeparator class="to-ring/20 data-[state=inactive]:from-ring/20 m-0 min-w-6 bg-transparent bg-linear-to-r from-blue-500 data-[state=completed]:to-blue-500 rtl:bg-linear-to-l" />
                    </StepperItem>
                    <StepperItem step=2 loading=true class="gap-1.5">
                        <StepperTrigger class="-m-1 gap-1.5 p-1">
                            <StepperIndicator class="bg-ring/20 text-ring/50 size-4 data-[state=active]:bg-blue-500 data-[state=active]:text-white data-[state=completed]:bg-blue-500 data-[state=completed]:text-white" />
                            <StepperTitle class="data-[state=inactive]:text-muted-foreground whitespace-nowrap @max-2xl:not-data-[state=active]:sr-only">
                                "Paperwork"
                            </StepperTitle>
                            {move || (2 < current.get()).then(|| view! {
                                    <span class="sr-only">", completed"</span>
                            })}
                        </StepperTrigger>
                        <StepperSeparator class="to-ring/20 data-[state=inactive]:from-ring/20 m-0 min-w-6 bg-transparent bg-linear-to-r from-blue-500 data-[state=completed]:to-blue-500 rtl:bg-linear-to-l" />
                    </StepperItem>
                    <StepperItem step=3 loading=true class="gap-1.5">
                        <StepperTrigger class="-m-1 gap-1.5 p-1">
                            <StepperIndicator class="bg-ring/20 text-ring/50 size-4 data-[state=active]:bg-blue-500 data-[state=active]:text-white data-[state=completed]:bg-blue-500 data-[state=completed]:text-white" />
                            <StepperTitle class="data-[state=inactive]:text-muted-foreground whitespace-nowrap @max-2xl:not-data-[state=active]:sr-only">
                                "Store Tour"
                            </StepperTitle>
                            {move || (3 < current.get()).then(|| view! {
                                    <span class="sr-only">", completed"</span>
                            })}
                        </StepperTrigger>
                        <StepperSeparator class="to-ring/20 data-[state=inactive]:from-ring/20 m-0 min-w-6 bg-transparent bg-linear-to-r from-blue-500 data-[state=completed]:to-blue-500 rtl:bg-linear-to-l" />
                    </StepperItem>
                    <StepperItem step=4 loading=true class="gap-1.5">
                        <StepperTrigger class="-m-1 gap-1.5 p-1">
                            <StepperIndicator class="bg-ring/20 text-ring/50 size-4 data-[state=active]:bg-blue-500 data-[state=active]:text-white data-[state=completed]:bg-blue-500 data-[state=completed]:text-white" />
                            <StepperTitle class="data-[state=inactive]:text-muted-foreground whitespace-nowrap @max-2xl:not-data-[state=active]:sr-only">
                                "Job Training"
                            </StepperTitle>
                            {move || (4 < current.get()).then(|| view! {
                                    <span class="sr-only">", completed"</span>
                            })}
                        </StepperTrigger>
                        <StepperSeparator class="to-ring/20 data-[state=inactive]:from-ring/20 m-0 min-w-6 bg-transparent bg-linear-to-r from-blue-500 data-[state=completed]:to-blue-500 rtl:bg-linear-to-l" />
                    </StepperItem>
                    <StepperItem step=5 loading=true class="gap-1.5">
                        <StepperTrigger tabindex=Signal::derive(move || if current.get() > 5 { Some(0) } else { None }) class="-m-1 gap-1.5 p-1">
                            <StepperIndicator class="bg-ring/20 text-ring/50 size-4 data-[state=active]:bg-blue-500 data-[state=active]:text-white data-[state=completed]:bg-blue-500 data-[state=completed]:text-white" />
                            <StepperTitle class="data-[state=inactive]:text-muted-foreground whitespace-nowrap @max-2xl:not-data-[state=active]:sr-only">
                                "First Shift"
                            </StepperTitle>
                            {move || (5 < current.get()).then(|| view! {
                                    <span class="sr-only">", completed"</span>
                            })}
                        </StepperTrigger>
                    </StepperItem>
                </StepperNav>
            </div>
            <StepperPanel class="text-center">
                <StepperContent value=1>
                    <p class="text-muted-foreground text-xs">
                        "Step "
                        {"1"}
                        {" of "}
                        {"5"}
                    </p>
                    <p class="text-sm font-medium">"Registration"</p>
                    <p class="text-muted-foreground text-sm">"Account created and start date confirmed."</p>
                </StepperContent>
                <StepperContent value=2>
                    <p class="text-muted-foreground text-xs">
                        "Step "
                        {"2"}
                        {" of "}
                        {"5"}
                    </p>
                    <p class="text-sm font-medium">"Paperwork"</p>
                    <p class="text-muted-foreground text-sm">"Tax forms, direct deposit and ID checked."</p>
                </StepperContent>
                <StepperContent value=3>
                    <p class="text-muted-foreground text-xs">
                        "Step "
                        {"3"}
                        {" of "}
                        {"5"}
                    </p>
                    <p class="text-sm font-medium">"Store Tour"</p>
                    <p class="text-muted-foreground text-sm">
                        "Walk the floor and stockroom with your manager."
                    </p>
                </StepperContent>
                <StepperContent value=4>
                    <p class="text-muted-foreground text-xs">
                        "Step "
                        {"4"}
                        {" of "}
                        {"5"}
                    </p>
                    <p class="text-sm font-medium">"Job Training"</p>
                    <p class="text-muted-foreground text-sm">
                        "Register, returns and safety modules, about 2 hours."
                    </p>
                </StepperContent>
                <StepperContent value=5>
                    <p class="text-muted-foreground text-xs">
                        "Step "
                        {"5"}
                        {" of "}
                        {"5"}
                    </p>
                    <p class="text-sm font-medium">"First Shift"</p>
                    <p class="text-muted-foreground text-sm">
                        "Saturday from 9:00 AM, paired with a team buddy."
                    </p>
                </StepperContent>
                <StepperContent value=6>
                    <p class="text-muted-foreground text-xs">
                        "All "
                        {"5"}
                        {" steps done"}
                    </p>
                    <p class="text-sm font-medium">"Onboarding complete"</p>
                    <p class="text-muted-foreground text-sm">"Welcome to the team."</p>
                </StepperContent>
                <div class="mt-3 flex justify-center gap-2">
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm disabled=Signal::derive(move || current.get() == 1) on:click=move |_| {
                            let step = current.get() - 1;
                            current.set(step);
                            if step == 1 { let _ = next_ref.get_untracked().map(|el| el.focus()); }
                            if step > 5 { let _ = prev_ref.get_untracked().map(|el| el.focus()); }
                        } {..} node_ref=prev_ref>
                        "Previous"
                    </Button>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm disabled=Signal::derive(move || current.get() > 5) on:click=move |_| {
                            let step = current.get() + 1;
                            current.set(step);
                            if step == 1 { let _ = next_ref.get_untracked().map(|el| el.focus()); }
                            if step > 5 { let _ = prev_ref.get_untracked().map(|el| el.focus()); }
                        } {..} node_ref=next_ref>
                        "Next"
                    </Button>
                </div>
            </StepperPanel>
        </Stepper>
    }
}
