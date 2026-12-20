use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CStepper41() -> impl IntoView {
    let current = RwSignal::new(3);
    let prev_ref = NodeRef::<leptos::html::Button>::new();
    let next_ref = NodeRef::<leptos::html::Button>::new();
    view! {
        <Stepper value=current on_value_change=move |next| current.set(next) orientation=Orientation::Vertical indicators=StepIndicators::default().completed(|| view! {
                <span class="border-success bg-success/10 text-success flex size-3.5 items-center justify-center rounded-full border">
                    <Icon icon=lucide::CHECK_ICON decorative=false stroke_width="2.88" class="size-2.5 *:stroke-[2.88]" attr:aria-hidden="true" />
                </span>
            }).inactive(|| view! {
                <Icon icon=lucide::CIRCLE_DASHED_ICON decorative=false class="text-ring/60 size-3.5" attr:aria-hidden="true" />
            }).loading(|| view! {
                <svg viewBox="0 0 14 14" fill="none" stroke-width="1.2" class="size-3.5" aria-hidden="true" inner_html={r##"<circle cx="7" cy="7" r="6" pathLength="40" stroke-dasharray="3 1" transform="rotate(-54 7 7)" class="stroke-ring/80" /><circle cx="7" cy="7" r="6" pathLength="360" stroke-dasharray="140 220" stroke-dashoffset="118" class="origin-center stroke-blue-500 motion-safe:animate-spin" />"##} />
            }) class="@container mx-auto max-w-lg" attr:aria-label="Incident response">
            <div class="flex flex-col gap-6 @md:flex-row @md:items-start">
                <Frame variant=FrameVariant::Ghost spacing=FrameSpacing::Xs class="w-45 shrink-0 bg-transparent p-0 [--frame-panel-py-base:--spacing(1.5)]">
                    <StepperNav class="gap-1.5">
                        <StepperItem step=1 loading=true>
                            <StepperTrigger id="c-stepper-41-id-tab-1" controls="c-stepper-41-id-panel" render=frame_panel_as() class="hover:bg-muted/50 data-[state=active]:bg-muted/50 w-full gap-2 rounded-[calc(var(--frame-panel-radius)-3px)] border-transparent bg-transparent px-[calc(var(--frame-panel-px)-1px)] shadow-none data-[state=active]:border-(--frame-panel-border-color)">
                                <StepperIndicator class="size-3.5 overflow-visible bg-transparent data-[state=active]:bg-transparent data-[state=completed]:bg-transparent" />
                                <StepperTitle class="data-[state=inactive]:text-muted-foreground min-w-0 flex-1 truncate leading-5 data-[state=active]:text-blue-500">
                                    "Resolution"
                                </StepperTitle>
                                <span class="sr-only">
                                    ", "
                                    {move || if 1 < current.get() { "completed" } else if current.get() == 1 { "in progress" } else { "upcoming" }}
                                </span>
                                {move || (current.get() == 1).then(|| view! {
                                        <span aria-hidden="true" class="pointer-events-none absolute start-0 top-1/2 h-5 w-0.5 -translate-y-1/2 rounded-e-full bg-blue-500" />
                                })}
                            </StepperTrigger>
                        </StepperItem>
                        <StepperItem step=2 loading=true>
                            <StepperTrigger id="c-stepper-41-id-tab-2" controls="c-stepper-41-id-panel" render=frame_panel_as() class="hover:bg-muted/50 data-[state=active]:bg-muted/50 w-full gap-2 rounded-[calc(var(--frame-panel-radius)-3px)] border-transparent bg-transparent px-[calc(var(--frame-panel-px)-1px)] shadow-none data-[state=active]:border-(--frame-panel-border-color)">
                                <StepperIndicator class="size-3.5 overflow-visible bg-transparent data-[state=active]:bg-transparent data-[state=completed]:bg-transparent" />
                                <StepperTitle class="data-[state=inactive]:text-muted-foreground min-w-0 flex-1 truncate leading-5 data-[state=active]:text-blue-500">
                                    "Scoping"
                                </StepperTitle>
                                <span class="sr-only">
                                    ", "
                                    {move || if 2 < current.get() { "completed" } else if current.get() == 2 { "in progress" } else { "upcoming" }}
                                </span>
                                {move || (current.get() == 2).then(|| view! {
                                        <span aria-hidden="true" class="pointer-events-none absolute start-0 top-1/2 h-5 w-0.5 -translate-y-1/2 rounded-e-full bg-blue-500" />
                                })}
                            </StepperTrigger>
                        </StepperItem>
                        <StepperItem step=3 loading=true>
                            <StepperTrigger id="c-stepper-41-id-tab-3" controls="c-stepper-41-id-panel" render=frame_panel_as() class="hover:bg-muted/50 data-[state=active]:bg-muted/50 w-full gap-2 rounded-[calc(var(--frame-panel-radius)-3px)] border-transparent bg-transparent px-[calc(var(--frame-panel-px)-1px)] shadow-none data-[state=active]:border-(--frame-panel-border-color)">
                                <StepperIndicator class="size-3.5 overflow-visible bg-transparent data-[state=active]:bg-transparent data-[state=completed]:bg-transparent" />
                                <StepperTitle class="data-[state=inactive]:text-muted-foreground min-w-0 flex-1 truncate leading-5 data-[state=active]:text-blue-500">
                                    "Execution"
                                </StepperTitle>
                                <span class="sr-only">
                                    ", "
                                    {move || if 3 < current.get() { "completed" } else if current.get() == 3 { "in progress" } else { "upcoming" }}
                                </span>
                                {move || (current.get() == 3).then(|| view! {
                                        <span aria-hidden="true" class="pointer-events-none absolute start-0 top-1/2 h-5 w-0.5 -translate-y-1/2 rounded-e-full bg-blue-500" />
                                })}
                            </StepperTrigger>
                        </StepperItem>
                        <StepperItem step=4 loading=true>
                            <StepperTrigger id="c-stepper-41-id-tab-4" controls="c-stepper-41-id-panel" render=frame_panel_as() class="hover:bg-muted/50 data-[state=active]:bg-muted/50 w-full gap-2 rounded-[calc(var(--frame-panel-radius)-3px)] border-transparent bg-transparent px-[calc(var(--frame-panel-px)-1px)] shadow-none data-[state=active]:border-(--frame-panel-border-color)">
                                <StepperIndicator class="size-3.5 overflow-visible bg-transparent data-[state=active]:bg-transparent data-[state=completed]:bg-transparent" />
                                <StepperTitle class="data-[state=inactive]:text-muted-foreground min-w-0 flex-1 truncate leading-5 data-[state=active]:text-blue-500">
                                    "Verification"
                                </StepperTitle>
                                <span class="sr-only">
                                    ", "
                                    {move || if 4 < current.get() { "completed" } else if current.get() == 4 { "in progress" } else { "upcoming" }}
                                </span>
                                {move || (current.get() == 4).then(|| view! {
                                        <span aria-hidden="true" class="pointer-events-none absolute start-0 top-1/2 h-5 w-0.5 -translate-y-1/2 rounded-e-full bg-blue-500" />
                                })}
                            </StepperTrigger>
                        </StepperItem>
                        <StepperItem step=5 loading=true>
                            <StepperTrigger id="c-stepper-41-id-tab-5" controls="c-stepper-41-id-panel" render=frame_panel_as() class="hover:bg-muted/50 data-[state=active]:bg-muted/50 w-full gap-2 rounded-[calc(var(--frame-panel-radius)-3px)] border-transparent bg-transparent px-[calc(var(--frame-panel-px)-1px)] shadow-none data-[state=active]:border-(--frame-panel-border-color)">
                                <StepperIndicator class="size-3.5 overflow-visible bg-transparent data-[state=active]:bg-transparent data-[state=completed]:bg-transparent" />
                                <StepperTitle class="data-[state=inactive]:text-muted-foreground min-w-0 flex-1 truncate leading-5 data-[state=active]:text-blue-500">
                                    "Approval"
                                </StepperTitle>
                                <span class="sr-only">
                                    ", "
                                    {move || if 5 < current.get() { "completed" } else if current.get() == 5 { "in progress" } else { "upcoming" }}
                                </span>
                                {move || (current.get() == 5).then(|| view! {
                                        <span aria-hidden="true" class="pointer-events-none absolute start-0 top-1/2 h-5 w-0.5 -translate-y-1/2 rounded-e-full bg-blue-500" />
                                })}
                            </StepperTrigger>
                        </StepperItem>
                        <StepperItem step=6 loading=true>
                            <StepperTrigger tabindex=Signal::derive(move || if current.get() > 6 { Some(0) } else { None }) id="c-stepper-41-id-tab-6" controls="c-stepper-41-id-panel" render=frame_panel_as() class="hover:bg-muted/50 data-[state=active]:bg-muted/50 w-full gap-2 rounded-[calc(var(--frame-panel-radius)-3px)] border-transparent bg-transparent px-[calc(var(--frame-panel-px)-1px)] shadow-none data-[state=active]:border-(--frame-panel-border-color)">
                                <StepperIndicator class="size-3.5 overflow-visible bg-transparent data-[state=active]:bg-transparent data-[state=completed]:bg-transparent" />
                                <StepperTitle class="data-[state=inactive]:text-muted-foreground min-w-0 flex-1 truncate leading-5 data-[state=active]:text-blue-500">
                                    "Summary"
                                </StepperTitle>
                                <span class="sr-only">
                                    ", "
                                    {move || if 6 < current.get() { "completed" } else if current.get() == 6 { "in progress" } else { "upcoming" }}
                                </span>
                                {move || (current.get() == 6).then(|| view! {
                                        <span aria-hidden="true" class="pointer-events-none absolute start-0 top-1/2 h-5 w-0.5 -translate-y-1/2 rounded-e-full bg-blue-500" />
                                })}
                            </StepperTrigger>
                        </StepperItem>
                    </StepperNav>
                </Frame>
                <Separator attr:aria-hidden="true" class="@md:hidden" />
                <Separator attr:aria-hidden="true" orientation=Orientation::Vertical class="hidden @md:block" />
                <div class="flex min-w-0 flex-1 flex-col gap-3 px-2 text-start @md:px-0">
                    <StepperPanel>
                        <StepperContent value=1>
                            <div id="c-stepper-41-id-panel">
                                <p class="text-muted-foreground text-xs">
                                    "Step "
                                    {"1"}
                                    {" of "}
                                    {"6"}
                                </p>
                                <p class="text-sm font-medium">"Resolution"</p>
                                <p class="text-muted-foreground text-sm text-pretty">
                                    "Weighing a rollback against a hotfix."
                                </p>
                            </div>
                        </StepperContent>
                        <StepperContent value=2>
                            <div id="c-stepper-41-id-panel">
                                <p class="text-muted-foreground text-xs">
                                    "Step "
                                    {"2"}
                                    {" of "}
                                    {"6"}
                                </p>
                                <p class="text-sm font-medium">"Scoping"</p>
                                <p class="text-muted-foreground text-sm text-pretty">
                                    "Confirming only 6 pods in eu-west-1 are hit."
                                </p>
                            </div>
                        </StepperContent>
                        <StepperContent value=3>
                            <div id="c-stepper-41-id-panel">
                                <p class="text-muted-foreground text-xs">
                                    "Step "
                                    {"3"}
                                    {" of "}
                                    {"6"}
                                </p>
                                <p class="text-sm font-medium">"Execution"</p>
                                <p class="text-muted-foreground text-sm text-pretty">
                                    "Rolling api-gateway back to v2.14.1."
                                </p>
                            </div>
                        </StepperContent>
                        <StepperContent value=4>
                            <div id="c-stepper-41-id-panel">
                                <p class="text-muted-foreground text-xs">
                                    "Step "
                                    {"4"}
                                    {" of "}
                                    {"6"}
                                </p>
                                <p class="text-sm font-medium">"Verification"</p>
                                <p class="text-muted-foreground text-sm text-pretty">
                                    "Watching error rate and p95 latency."
                                </p>
                            </div>
                        </StepperContent>
                        <StepperContent value=5>
                            <div id="c-stepper-41-id-panel">
                                <p class="text-muted-foreground text-xs">
                                    "Step "
                                    {"5"}
                                    {" of "}
                                    {"6"}
                                </p>
                                <p class="text-sm font-medium">"Approval"</p>
                                <p class="text-muted-foreground text-sm text-pretty">
                                    "Waiting on the incident lead to sign off."
                                </p>
                            </div>
                        </StepperContent>
                        <StepperContent value=6>
                            <div id="c-stepper-41-id-panel">
                                <p class="text-muted-foreground text-xs">
                                    "Step "
                                    {"6"}
                                    {" of "}
                                    {"6"}
                                </p>
                                <p class="text-sm font-medium">"Summary"</p>
                                <p class="text-muted-foreground text-sm text-pretty">
                                    "Writing up the root cause and follow-ups."
                                </p>
                            </div>
                        </StepperContent>
                        <StepperContent value=7>
                            <div id="c-stepper-41-id-panel">
                                <p class="text-muted-foreground text-xs">
                                    "All "
                                    {"6"}
                                    {" steps done"}
                                </p>
                                <p class="text-sm font-medium">"Response complete"</p>
                                <p class="text-muted-foreground text-sm text-pretty">
                                    "The incident is approved, summarized and closed."
                                </p>
                            </div>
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
            </div>
        </Stepper>
    }
}
