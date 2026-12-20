use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CStepper42() -> impl IntoView {
    let current = RwSignal::new(2);
    let prev_ref = NodeRef::<leptos::html::Button>::new();
    let next_ref = NodeRef::<leptos::html::Button>::new();
    view! {
        <Stepper value=current on_value_change=move |next| current.set(next) orientation=Orientation::Vertical indicators=StepIndicators::default().active(|| view! {
                <span class="flex h-10 flex-col justify-between">
                    <span class="h-2 w-0.5 rounded-full bg-blue-500" />
                    <span class="h-2 w-0.5 rounded-full bg-blue-500" />
                    <span class="h-2 w-0.5 rounded-full bg-blue-500" />
                    <span class="h-2 w-0.5 rounded-full bg-blue-500" />
                </span>
            }) class="@container mx-auto max-w-lg" attr:aria-label="Incident resolution">
            <div class="mx-auto flex max-w-52 flex-col gap-6 @md:max-w-none @md:flex-row @md:items-start">
                <StepperNav class="w-full gap-3 @md:w-52 @md:shrink-0">
                    <StepperItem step=1 class="items-stretch">
                        <StepperTrigger class="gap-1.5 focus-visible:ring-0">
                            <StepperIndicator class="bg-input data-[state=completed]:bg-success h-10 w-0.5 data-[state=active]:bg-transparent" />
                            <div class="ring-ring/50 flex min-w-0 flex-col justify-center self-stretch rounded-full px-2.5 text-start in-focus-visible:ring-3">
                                <StepperTitle class="data-[state=inactive]:text-muted-foreground truncate leading-5">
                                    "Resolution Planning"
                                </StepperTitle>
                                <StepperDescription class="text-xs whitespace-nowrap">
                                    "Step "
                                    {"1"}
                                </StepperDescription>
                                {move || (1 < current.get()).then(|| view! {
                                        <span class="sr-only">", completed"</span>
                                })}
                            </div>
                        </StepperTrigger>
                    </StepperItem>
                    <StepperItem step=2 class="items-stretch">
                        <StepperTrigger class="gap-1.5 focus-visible:ring-0">
                            <StepperIndicator class="bg-input data-[state=completed]:bg-success h-10 w-0.5 data-[state=active]:bg-transparent" />
                            <div class="ring-ring/50 flex min-w-0 flex-col justify-center self-stretch rounded-full px-2.5 text-start in-focus-visible:ring-3">
                                <StepperTitle class="data-[state=inactive]:text-muted-foreground truncate leading-5">
                                    "Scope Alignment"
                                </StepperTitle>
                                <StepperDescription class="text-xs whitespace-nowrap">
                                    "Step "
                                    {"2"}
                                </StepperDescription>
                                {move || (2 < current.get()).then(|| view! {
                                        <span class="sr-only">", completed"</span>
                                })}
                            </div>
                        </StepperTrigger>
                    </StepperItem>
                    <StepperItem step=3 class="items-stretch">
                        <StepperTrigger class="gap-1.5 focus-visible:ring-0">
                            <StepperIndicator class="bg-input data-[state=completed]:bg-success h-10 w-0.5 data-[state=active]:bg-transparent" />
                            <div class="ring-ring/50 flex min-w-0 flex-col justify-center self-stretch rounded-full px-2.5 text-start in-focus-visible:ring-3">
                                <StepperTitle class="data-[state=inactive]:text-muted-foreground truncate leading-5">
                                    "Implementation"
                                </StepperTitle>
                                <StepperDescription class="text-xs whitespace-nowrap">
                                    "Step "
                                    {"3"}
                                </StepperDescription>
                                {move || (3 < current.get()).then(|| view! {
                                        <span class="sr-only">", completed"</span>
                                })}
                            </div>
                        </StepperTrigger>
                    </StepperItem>
                    <StepperItem step=4 class="items-stretch">
                        <StepperTrigger class="gap-1.5 focus-visible:ring-0">
                            <StepperIndicator class="bg-input data-[state=completed]:bg-success h-10 w-0.5 data-[state=active]:bg-transparent" />
                            <div class="ring-ring/50 flex min-w-0 flex-col justify-center self-stretch rounded-full px-2.5 text-start in-focus-visible:ring-3">
                                <StepperTitle class="data-[state=inactive]:text-muted-foreground truncate leading-5">
                                    "Outcome Verification"
                                </StepperTitle>
                                <StepperDescription class="text-xs whitespace-nowrap">
                                    "Step "
                                    {"4"}
                                </StepperDescription>
                                {move || (4 < current.get()).then(|| view! {
                                        <span class="sr-only">", completed"</span>
                                })}
                            </div>
                        </StepperTrigger>
                    </StepperItem>
                    <StepperItem step=5 class="items-stretch">
                        <StepperTrigger tabindex=Signal::derive(move || if current.get() > 5 { Some(0) } else { None }) class="gap-1.5 focus-visible:ring-0">
                            <StepperIndicator class="bg-input data-[state=completed]:bg-success h-10 w-0.5 data-[state=active]:bg-transparent" />
                            <div class="ring-ring/50 flex min-w-0 flex-col justify-center self-stretch rounded-full px-2.5 text-start in-focus-visible:ring-3">
                                <StepperTitle class="data-[state=inactive]:text-muted-foreground truncate leading-5">
                                    "Final Summary"
                                </StepperTitle>
                                <StepperDescription class="text-xs whitespace-nowrap">
                                    "Step "
                                    {"5"}
                                </StepperDescription>
                                {move || (5 < current.get()).then(|| view! {
                                        <span class="sr-only">", completed"</span>
                                })}
                            </div>
                        </StepperTrigger>
                    </StepperItem>
                </StepperNav>
                <Separator attr:aria-hidden="true" class="@md:hidden" />
                <Separator attr:aria-hidden="true" orientation=Orientation::Vertical class="hidden @md:block" />
                <div class="flex min-w-0 flex-1 flex-col gap-3 text-start">
                    <StepperPanel>
                        <StepperContent value=1>
                            <p class="text-muted-foreground text-xs">
                                "Step "
                                {"1"}
                                {" of "}
                                {"5"}
                            </p>
                            <p class="text-sm font-medium">"Resolution Planning"</p>
                            <p class="text-muted-foreground text-sm text-pretty">
                                "Hotfix chosen over a rollback, with an owner per service."
                            </p>
                        </StepperContent>
                        <StepperContent value=2>
                            <p class="text-muted-foreground text-xs">
                                "Step "
                                {"2"}
                                {" of "}
                                {"5"}
                            </p>
                            <p class="text-sm font-medium">"Scope Alignment"</p>
                            <p class="text-muted-foreground text-sm text-pretty">
                                "Checkout and payments are in scope, search waits a sprint."
                            </p>
                        </StepperContent>
                        <StepperContent value=3>
                            <p class="text-muted-foreground text-xs">
                                "Step "
                                {"3"}
                                {" of "}
                                {"5"}
                            </p>
                            <p class="text-sm font-medium">"Implementation"</p>
                            <p class="text-muted-foreground text-sm text-pretty">
                                "Rolling the patch out to 6 pods behind a feature flag."
                            </p>
                        </StepperContent>
                        <StepperContent value=4>
                            <p class="text-muted-foreground text-xs">
                                "Step "
                                {"4"}
                                {" of "}
                                {"5"}
                            </p>
                            <p class="text-sm font-medium">"Outcome Verification"</p>
                            <p class="text-muted-foreground text-sm text-pretty">
                                "Watching error rate and p95 latency for 30 minutes."
                            </p>
                        </StepperContent>
                        <StepperContent value=5>
                            <p class="text-muted-foreground text-xs">
                                "Step "
                                {"5"}
                                {" of "}
                                {"5"}
                            </p>
                            <p class="text-sm font-medium">"Final Summary"</p>
                            <p class="text-muted-foreground text-sm text-pretty">
                                "Root cause, timeline and follow-ups for the postmortem."
                            </p>
                        </StepperContent>
                        <StepperContent value=6>
                            <p class="text-muted-foreground text-xs">
                                "All "
                                {"5"}
                                {" steps done"}
                            </p>
                            <p class="text-sm font-medium">"Incident resolved"</p>
                            <p class="text-muted-foreground text-sm text-pretty">
                                "The final summary is shared and the incident closed."
                            </p>
                        </StepperContent>
                    </StepperPanel>
                    <div class="flex justify-start gap-2">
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
                </div>
            </div>
        </Stepper>
    }
}
