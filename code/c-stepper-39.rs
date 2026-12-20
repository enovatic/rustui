use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CStepper39() -> impl IntoView {
    let current = RwSignal::new(2);
    let prev_ref = NodeRef::<leptos::html::Button>::new();
    let next_ref = NodeRef::<leptos::html::Button>::new();
    view! {
        <Stepper value=current on_value_change=move |next| current.set(next) orientation=Orientation::Vertical indicators=StepIndicators::default().completed(|| view! {
                <Icon icon=lucide::CHECK_ICON decorative=false class="size-2.5" attr:aria-hidden="true" />
            }) class="@container w-full max-w-xl pt-2" attr:aria-label="Incident resolution">
            <div class="flex flex-col gap-6 @md:flex-row @md:items-start">
                <Frame spacing=FrameSpacing::Xs class="w-full max-w-60 shrink-0 border-0 bg-transparent p-0">
                    <StepperNav class="gap-2">
                        <StepperItem step=1 class="relative isolate">
                            <StepperTrigger id="c-stepper-39-id-tab-1" controls="c-stepper-39-id-panel" render=frame_panel_as() class="hover:border-ring/60 data-[state=active]:border-ring/50 data-[state=active]:bg-input/20 data-[state=completed]:border-success data-[state=completed]:from-success/5 data-[state=completed]:to-success/5 w-full gap-2 rounded-(--frame-panel-radius) px-2.5 shadow-none data-[state=completed]:bg-linear-to-b">
                                <IconTile variant=Signal::derive(move || if 1 < current.get() { IconTileVariant::Solid } else { IconTileVariant::Outline }) size=IconTileSize::Xs class=Signal::derive(move || cn!("shadow-xs [--icon-tile-size:--spacing(7)]", if 1 < current.get() { "bg-success border border-white/15 text-white" } else { "border-ring/30" })) attr:aria-hidden="true">
                                    <Icon icon=lucide::LIST_CHECKS_ICON />
                                </IconTile>
                                <div class="flex min-w-0 flex-col">
                                    <StepperTitle class="data-[state=completed]:text-success-foreground dark:data-[state=completed]:text-success truncate leading-5">
                                        "Resolution"
                                    </StepperTitle>
                                    <StepperDescription class="truncate text-xs">
                                        "Step "
                                        {"1"}
                                    </StepperDescription>
                                    {move || (1 < current.get()).then(|| view! {
                                            <span class="sr-only">", completed"</span>
                                    })}
                                </div>
                            </StepperTrigger>
                            <StepperIndicator class="data-[state=completed]:bg-success pointer-events-none absolute end-[calc(max(0px,var(--frame-panel-radius))*0.4-0.4375rem)] top-[calc(max(0px,var(--frame-panel-radius))*0.1-0.4375rem)] z-10 size-3.5 border border-white/8 shadow-sm not-data-[state=completed]:hidden data-[state=completed]:text-white" />
                        </StepperItem>
                        <StepperItem step=2 class="relative isolate">
                            <StepperTrigger id="c-stepper-39-id-tab-2" controls="c-stepper-39-id-panel" render=frame_panel_as() class="hover:border-ring/60 data-[state=active]:border-ring/50 data-[state=active]:bg-input/20 data-[state=completed]:border-success data-[state=completed]:from-success/5 data-[state=completed]:to-success/5 w-full gap-2 rounded-(--frame-panel-radius) px-2.5 shadow-none data-[state=completed]:bg-linear-to-b">
                                <IconTile variant=Signal::derive(move || if 2 < current.get() { IconTileVariant::Solid } else { IconTileVariant::Outline }) size=IconTileSize::Xs class=Signal::derive(move || cn!("shadow-xs [--icon-tile-size:--spacing(7)]", if 2 < current.get() { "bg-success border border-white/15 text-white" } else { "border-ring/30" })) attr:aria-hidden="true">
                                    <Icon icon=lucide::WORKFLOW_ICON />
                                </IconTile>
                                <div class="flex min-w-0 flex-col">
                                    <StepperTitle class="data-[state=completed]:text-success-foreground dark:data-[state=completed]:text-success truncate leading-5">
                                        "Execute"
                                    </StepperTitle>
                                    <StepperDescription class="truncate text-xs">
                                        "Step "
                                        {"2"}
                                    </StepperDescription>
                                    {move || (2 < current.get()).then(|| view! {
                                            <span class="sr-only">", completed"</span>
                                    })}
                                </div>
                            </StepperTrigger>
                            <StepperIndicator class="data-[state=completed]:bg-success pointer-events-none absolute end-[calc(max(0px,var(--frame-panel-radius))*0.4-0.4375rem)] top-[calc(max(0px,var(--frame-panel-radius))*0.1-0.4375rem)] z-10 size-3.5 border border-white/8 shadow-sm not-data-[state=completed]:hidden data-[state=completed]:text-white" />
                        </StepperItem>
                        <StepperItem step=3 class="relative isolate">
                            <StepperTrigger id="c-stepper-39-id-tab-3" controls="c-stepper-39-id-panel" render=frame_panel_as() class="hover:border-ring/60 data-[state=active]:border-ring/50 data-[state=active]:bg-input/20 data-[state=completed]:border-success data-[state=completed]:from-success/5 data-[state=completed]:to-success/5 w-full gap-2 rounded-(--frame-panel-radius) px-2.5 shadow-none data-[state=completed]:bg-linear-to-b">
                                <IconTile variant=Signal::derive(move || if 3 < current.get() { IconTileVariant::Solid } else { IconTileVariant::Outline }) size=IconTileSize::Xs class=Signal::derive(move || cn!("shadow-xs [--icon-tile-size:--spacing(7)]", if 3 < current.get() { "bg-success border border-white/15 text-white" } else { "border-ring/30" })) attr:aria-hidden="true">
                                    <Icon icon=lucide::CLIPBOARD_CHECK_ICON />
                                </IconTile>
                                <div class="flex min-w-0 flex-col">
                                    <StepperTitle class="data-[state=completed]:text-success-foreground dark:data-[state=completed]:text-success truncate leading-5">
                                        "Verify"
                                    </StepperTitle>
                                    <StepperDescription class="truncate text-xs">
                                        "Step "
                                        {"3"}
                                    </StepperDescription>
                                    {move || (3 < current.get()).then(|| view! {
                                            <span class="sr-only">", completed"</span>
                                    })}
                                </div>
                            </StepperTrigger>
                            <StepperIndicator class="data-[state=completed]:bg-success pointer-events-none absolute end-[calc(max(0px,var(--frame-panel-radius))*0.4-0.4375rem)] top-[calc(max(0px,var(--frame-panel-radius))*0.1-0.4375rem)] z-10 size-3.5 border border-white/8 shadow-sm not-data-[state=completed]:hidden data-[state=completed]:text-white" />
                        </StepperItem>
                        <StepperItem step=4 class="relative isolate">
                            <StepperTrigger tabindex=Signal::derive(move || if current.get() > 4 { Some(0) } else { None }) id="c-stepper-39-id-tab-4" controls="c-stepper-39-id-panel" render=frame_panel_as() class="hover:border-ring/60 data-[state=active]:border-ring/50 data-[state=active]:bg-input/20 data-[state=completed]:border-success data-[state=completed]:from-success/5 data-[state=completed]:to-success/5 w-full gap-2 rounded-(--frame-panel-radius) px-2.5 shadow-none data-[state=completed]:bg-linear-to-b">
                                <IconTile variant=Signal::derive(move || if 4 < current.get() { IconTileVariant::Solid } else { IconTileVariant::Outline }) size=IconTileSize::Xs class=Signal::derive(move || cn!("shadow-xs [--icon-tile-size:--spacing(7)]", if 4 < current.get() { "bg-success border border-white/15 text-white" } else { "border-ring/30" })) attr:aria-hidden="true">
                                    <Icon icon=lucide::SCROLL_TEXT_ICON />
                                </IconTile>
                                <div class="flex min-w-0 flex-col">
                                    <StepperTitle class="data-[state=completed]:text-success-foreground dark:data-[state=completed]:text-success truncate leading-5">
                                        "Summary"
                                    </StepperTitle>
                                    <StepperDescription class="truncate text-xs">
                                        "Step "
                                        {"4"}
                                    </StepperDescription>
                                    {move || (4 < current.get()).then(|| view! {
                                            <span class="sr-only">", completed"</span>
                                    })}
                                </div>
                            </StepperTrigger>
                            <StepperIndicator class="data-[state=completed]:bg-success pointer-events-none absolute end-[calc(max(0px,var(--frame-panel-radius))*0.4-0.4375rem)] top-[calc(max(0px,var(--frame-panel-radius))*0.1-0.4375rem)] z-10 size-3.5 border border-white/8 shadow-sm not-data-[state=completed]:hidden data-[state=completed]:text-white" />
                        </StepperItem>
                    </StepperNav>
                </Frame>
                <Separator attr:aria-hidden="true" class="@md:hidden" />
                <Separator attr:aria-hidden="true" orientation=Orientation::Vertical class="hidden @md:block" />
                <div class="flex min-w-0 flex-1 flex-col gap-3 text-start">
                    <StepperPanel>
                        <StepperContent value=1>
                            <div id="c-stepper-39-id-panel">
                                <p class="text-sm font-medium">"Resolution"</p>
                                <p class="text-muted-foreground text-sm">
                                    "Choose between a rollback, a scale-out or a hotfix."
                                </p>
                            </div>
                        </StepperContent>
                        <StepperContent value=2>
                            <div id="c-stepper-39-id-panel">
                                <p class="text-sm font-medium">"Execute"</p>
                                <p class="text-muted-foreground text-sm">
                                    "Roll api-gateway back to v2.14.1 across 6 pods."
                                </p>
                            </div>
                        </StepperContent>
                        <StepperContent value=3>
                            <div id="c-stepper-39-id-panel">
                                <p class="text-sm font-medium">"Verify"</p>
                                <p class="text-muted-foreground text-sm">
                                    "Watch error rate and p95 latency for 10 minutes."
                                </p>
                            </div>
                        </StepperContent>
                        <StepperContent value=4>
                            <div id="c-stepper-39-id-panel">
                                <p class="text-sm font-medium">"Summary"</p>
                                <p class="text-muted-foreground text-sm">
                                    "Write up the timeline, root cause and follow-ups."
                                </p>
                            </div>
                        </StepperContent>
                        <StepperContent value=5>
                            <div id="c-stepper-39-id-panel">
                                <p class="text-sm font-medium">"Incident resolved"</p>
                                <p class="text-muted-foreground text-sm">
                                    "Every step is done and the incident closed."
                                </p>
                            </div>
                        </StepperContent>
                    </StepperPanel>
                    <div class="flex justify-start gap-2">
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
                </div>
            </div>
        </Stepper>
    }
}
