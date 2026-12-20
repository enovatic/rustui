use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CStepper40() -> impl IntoView {
    let current = RwSignal::new(3);
    let prev_ref = NodeRef::<leptos::html::Button>::new();
    let next_ref = NodeRef::<leptos::html::Button>::new();
    view! {
        <div class="@container mx-auto w-full max-w-lg">
            <Stepper value=current on_value_change=move |next| current.set(next) orientation=Orientation::Vertical indicators=StepIndicators::default().completed(|| view! {
                    <Icon icon=lucide::CHECK_ICON decorative=false class="size-2.5" attr:aria-hidden="true" />
                }) class="flex flex-col gap-6 @md:flex-row @md:items-start" attr:aria-label="Incident workflow">
                <Frame variant=FrameVariant::Ghost spacing=FrameSpacing::Xs class="w-full max-w-45 shrink-0 bg-transparent p-0 [--frame-panel-py-base:--spacing(1.5)]">
                    <StepperNav class="gap-1.5">
                        <StepperItem step=1>
                            <StepperTrigger render=frame_panel_as() class="text-muted-foreground hover:bg-muted/50 data-[state=active]:bg-muted/50 data-[state=completed]:text-foreground w-full gap-2 rounded-[calc(var(--frame-panel-radius)-3px)] border-transparent bg-transparent shadow-none data-[state=active]:border-(--frame-panel-border-color) data-[state=active]:text-blue-500">
                                <Icon icon=lucide::LIGHTBULB_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                                <StepperTitle class="min-w-0 flex-1 truncate leading-5">
                                    "Resolution"
                                </StepperTitle>
                                {move || (1 < current.get()).then(|| view! {
                                        <span class="sr-only">", completed"</span>
                                })}
                                <StepperIndicator class="data-[state=completed]:bg-success size-3.5 not-data-[state=completed]:hidden data-[state=completed]:text-white" />
                                {move || (current.get() == 1).then(|| view! {
                                        <span aria-hidden="true" class="pointer-events-none absolute start-0 top-1/2 h-5 w-0.5 -translate-y-1/2 rounded-e-full bg-blue-500" />
                                })}
                            </StepperTrigger>
                        </StepperItem>
                        <StepperItem step=2>
                            <StepperTrigger render=frame_panel_as() class="text-muted-foreground hover:bg-muted/50 data-[state=active]:bg-muted/50 data-[state=completed]:text-foreground w-full gap-2 rounded-[calc(var(--frame-panel-radius)-3px)] border-transparent bg-transparent shadow-none data-[state=active]:border-(--frame-panel-border-color) data-[state=active]:text-blue-500">
                                <Icon icon=lucide::TARGET_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                                <StepperTitle class="min-w-0 flex-1 truncate leading-5">
                                    "Scoping"
                                </StepperTitle>
                                {move || (2 < current.get()).then(|| view! {
                                        <span class="sr-only">", completed"</span>
                                })}
                                <StepperIndicator class="data-[state=completed]:bg-success size-3.5 not-data-[state=completed]:hidden data-[state=completed]:text-white" />
                                {move || (current.get() == 2).then(|| view! {
                                        <span aria-hidden="true" class="pointer-events-none absolute start-0 top-1/2 h-5 w-0.5 -translate-y-1/2 rounded-e-full bg-blue-500" />
                                })}
                            </StepperTrigger>
                        </StepperItem>
                        <StepperItem step=3>
                            <StepperTrigger render=frame_panel_as() class="text-muted-foreground hover:bg-muted/50 data-[state=active]:bg-muted/50 data-[state=completed]:text-foreground w-full gap-2 rounded-[calc(var(--frame-panel-radius)-3px)] border-transparent bg-transparent shadow-none data-[state=active]:border-(--frame-panel-border-color) data-[state=active]:text-blue-500">
                                <Icon icon=lucide::WORKFLOW_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                                <StepperTitle class="min-w-0 flex-1 truncate leading-5">
                                    "Execution"
                                </StepperTitle>
                                {move || (3 < current.get()).then(|| view! {
                                        <span class="sr-only">", completed"</span>
                                })}
                                <StepperIndicator class="data-[state=completed]:bg-success size-3.5 not-data-[state=completed]:hidden data-[state=completed]:text-white" />
                                {move || (current.get() == 3).then(|| view! {
                                        <span aria-hidden="true" class="pointer-events-none absolute start-0 top-1/2 h-5 w-0.5 -translate-y-1/2 rounded-e-full bg-blue-500" />
                                })}
                            </StepperTrigger>
                        </StepperItem>
                        <StepperItem step=4>
                            <StepperTrigger render=frame_panel_as() class="text-muted-foreground hover:bg-muted/50 data-[state=active]:bg-muted/50 data-[state=completed]:text-foreground w-full gap-2 rounded-[calc(var(--frame-panel-radius)-3px)] border-transparent bg-transparent shadow-none data-[state=active]:border-(--frame-panel-border-color) data-[state=active]:text-blue-500">
                                <Icon icon=lucide::CHECK_SQUARE_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                                <StepperTitle class="min-w-0 flex-1 truncate leading-5">
                                    "Verification"
                                </StepperTitle>
                                {move || (4 < current.get()).then(|| view! {
                                        <span class="sr-only">", completed"</span>
                                })}
                                <StepperIndicator class="data-[state=completed]:bg-success size-3.5 not-data-[state=completed]:hidden data-[state=completed]:text-white" />
                                {move || (current.get() == 4).then(|| view! {
                                        <span aria-hidden="true" class="pointer-events-none absolute start-0 top-1/2 h-5 w-0.5 -translate-y-1/2 rounded-e-full bg-blue-500" />
                                })}
                            </StepperTrigger>
                        </StepperItem>
                        <StepperItem step=5>
                            <StepperTrigger render=frame_panel_as() class="text-muted-foreground hover:bg-muted/50 data-[state=active]:bg-muted/50 data-[state=completed]:text-foreground w-full gap-2 rounded-[calc(var(--frame-panel-radius)-3px)] border-transparent bg-transparent shadow-none data-[state=active]:border-(--frame-panel-border-color) data-[state=active]:text-blue-500">
                                <Icon icon=lucide::CLOCK_CHECK_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                                <StepperTitle class="min-w-0 flex-1 truncate leading-5">
                                    "Approval"
                                </StepperTitle>
                                {move || (5 < current.get()).then(|| view! {
                                        <span class="sr-only">", completed"</span>
                                })}
                                <StepperIndicator class="data-[state=completed]:bg-success size-3.5 not-data-[state=completed]:hidden data-[state=completed]:text-white" />
                                {move || (current.get() == 5).then(|| view! {
                                        <span aria-hidden="true" class="pointer-events-none absolute start-0 top-1/2 h-5 w-0.5 -translate-y-1/2 rounded-e-full bg-blue-500" />
                                })}
                            </StepperTrigger>
                        </StepperItem>
                        <StepperItem step=6>
                            <StepperTrigger tabindex=Signal::derive(move || if current.get() > 6 { Some(0) } else { None }) render=frame_panel_as() class="text-muted-foreground hover:bg-muted/50 data-[state=active]:bg-muted/50 data-[state=completed]:text-foreground w-full gap-2 rounded-[calc(var(--frame-panel-radius)-3px)] border-transparent bg-transparent shadow-none data-[state=active]:border-(--frame-panel-border-color) data-[state=active]:text-blue-500">
                                <Icon icon=lucide::FILE_TEXT_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                                <StepperTitle class="min-w-0 flex-1 truncate leading-5">
                                    "Summary"
                                </StepperTitle>
                                {move || (6 < current.get()).then(|| view! {
                                        <span class="sr-only">", completed"</span>
                                })}
                                <StepperIndicator class="data-[state=completed]:bg-success size-3.5 not-data-[state=completed]:hidden data-[state=completed]:text-white" />
                                {move || (current.get() == 6).then(|| view! {
                                        <span aria-hidden="true" class="pointer-events-none absolute start-0 top-1/2 h-5 w-0.5 -translate-y-1/2 rounded-e-full bg-blue-500" />
                                })}
                            </StepperTrigger>
                        </StepperItem>
                    </StepperNav>
                </Frame>
                <Separator attr:aria-hidden="true" class="@md:hidden" />
                <Separator attr:aria-hidden="true" orientation=Orientation::Vertical class="hidden @md:block" />
                <div class="flex min-w-0 flex-1 flex-col gap-3 px-2.25 text-start @md:px-0">
                    <StepperPanel>
                        <StepperContent value=1>
                            <p class="text-muted-foreground text-xs">
                                "Step "
                                {"1"}
                                {" of "}
                                {"6"}
                            </p>
                            <p class="text-sm font-medium">"Resolution"</p>
                            <p class="text-muted-foreground text-sm text-pretty">
                                "Pick the fix: roll api-gateway back to v2.14.1."
                            </p>
                        </StepperContent>
                        <StepperContent value=2>
                            <p class="text-muted-foreground text-xs">
                                "Step "
                                {"2"}
                                {" of "}
                                {"6"}
                            </p>
                            <p class="text-sm font-medium">"Scoping"</p>
                            <p class="text-muted-foreground text-sm text-pretty">
                                "Limit the change to 6 pods in eu-west-1."
                            </p>
                        </StepperContent>
                        <StepperContent value=3>
                            <p class="text-muted-foreground text-xs">
                                "Step "
                                {"3"}
                                {" of "}
                                {"6"}
                            </p>
                            <p class="text-sm font-medium">"Execution"</p>
                            <p class="text-muted-foreground text-sm text-pretty">
                                "Replace the pods one at a time."
                            </p>
                        </StepperContent>
                        <StepperContent value=4>
                            <p class="text-muted-foreground text-xs">
                                "Step "
                                {"4"}
                                {" of "}
                                {"6"}
                            </p>
                            <p class="text-sm font-medium">"Verification"</p>
                            <p class="text-muted-foreground text-sm text-pretty">
                                "Watch error rate and p95 latency for 10 min."
                            </p>
                        </StepperContent>
                        <StepperContent value=5>
                            <p class="text-muted-foreground text-xs">
                                "Step "
                                {"5"}
                                {" of "}
                                {"6"}
                            </p>
                            <p class="text-sm font-medium">"Approval"</p>
                            <p class="text-muted-foreground text-sm text-pretty">
                                "The incident lead signs off on the fix."
                            </p>
                        </StepperContent>
                        <StepperContent value=6>
                            <p class="text-muted-foreground text-xs">
                                "Step "
                                {"6"}
                                {" of "}
                                {"6"}
                            </p>
                            <p class="text-sm font-medium">"Summary"</p>
                            <p class="text-muted-foreground text-sm text-pretty">
                                "Record the root cause and follow-ups."
                            </p>
                        </StepperContent>
                        <StepperContent value=7>
                            <p class="text-muted-foreground text-xs">
                                "All "
                                {"6"}
                                {" steps done"}
                            </p>
                            <p class="text-sm font-medium">"Incident closed"</p>
                            <p class="text-muted-foreground text-sm text-pretty">
                                "Approved and summarized, with every step done."
                            </p>
                        </StepperContent>
                    </StepperPanel>
                    <div class="flex justify-start gap-2">
                        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm disabled=Signal::derive(move || current.get() == 1) on:click=move |_| {
                                let step = current.get() - 1;
                                current.set(step);
                                if step == 1 { let _ = next_ref.get_untracked().map(|el| el.focus()); }
                                if step > 6 { let _ = prev_ref.get_untracked().map(|el| el.focus()); }
                            } {..} node_ref=prev_ref>
                            "Previous"
                        </Button>
                        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm disabled=Signal::derive(move || current.get() > 6) on:click=move |_| {
                                let step = current.get() + 1;
                                current.set(step);
                                if step == 1 { let _ = next_ref.get_untracked().map(|el| el.focus()); }
                                if step > 6 { let _ = prev_ref.get_untracked().map(|el| el.focus()); }
                            } {..} node_ref=next_ref>
                            "Next"
                        </Button>
                    </div>
                </div>
            </Stepper>
        </div>
    }
}
