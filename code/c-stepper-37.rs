use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CStepper37() -> impl IntoView {
    let current = RwSignal::new(2);
    let prev_ref = NodeRef::<leptos::html::Button>::new();
    let next_ref = NodeRef::<leptos::html::Button>::new();
    view! {
        <Stepper value=current on_value_change=move |next| current.set(next) indicators=StepIndicators::default().completed(|| view! {
                <Icon icon=lucide::CHECK_ICON decorative=false class="size-2.5" attr:aria-hidden="true" />
            }) class="@container flex max-w-150 flex-col gap-6 pt-2" attr:aria-label="Incident resolution">
            <Frame spacing=FrameSpacing::Xs class="border-0 bg-transparent p-0">
                <StepperNav class="grid grid-cols-2 gap-2 @xl:grid-cols-4">
                    <StepperItem step=1 class="isolate">
                        <StepperTrigger render=frame_panel_as() class="hover:border-ring/60 data-[state=active]:border-ring/50 data-[state=active]:bg-input/20 data-[state=completed]:border-success data-[state=completed]:from-success/5 data-[state=completed]:to-success/5 min-w-0 gap-2 overflow-visible rounded-(--frame-panel-radius) px-2.5 shadow-none data-[state=completed]:bg-linear-to-b">
                            <IconTile variant=Signal::derive(move || if 1 < current.get() { IconTileVariant::Solid } else { IconTileVariant::Outline }) size=IconTileSize::Xs class=Signal::derive(move || cn!("shadow-xs [--icon-tile-size:--spacing(7)]", if 1 < current.get() { "bg-success text-white ring-1 ring-white/15" } else { "border-ring/30" })) attr:aria-hidden="true">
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
                            <StepperIndicator class="data-[state=completed]:bg-success absolute end-[calc(max(0px,var(--frame-panel-radius))*0.4-8px)] top-[calc(max(0px,var(--frame-panel-radius))*0.2-9px)] size-3.5 shadow-sm ring-1 ring-white/8 not-data-[state=completed]:hidden data-[state=completed]:text-white" />
                        </StepperTrigger>
                    </StepperItem>
                    <StepperItem step=2 class="isolate">
                        <StepperTrigger render=frame_panel_as() class="hover:border-ring/60 data-[state=active]:border-ring/50 data-[state=active]:bg-input/20 data-[state=completed]:border-success data-[state=completed]:from-success/5 data-[state=completed]:to-success/5 min-w-0 gap-2 overflow-visible rounded-(--frame-panel-radius) px-2.5 shadow-none data-[state=completed]:bg-linear-to-b">
                            <IconTile variant=Signal::derive(move || if 2 < current.get() { IconTileVariant::Solid } else { IconTileVariant::Outline }) size=IconTileSize::Xs class=Signal::derive(move || cn!("shadow-xs [--icon-tile-size:--spacing(7)]", if 2 < current.get() { "bg-success text-white ring-1 ring-white/15" } else { "border-ring/30" })) attr:aria-hidden="true">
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
                            <StepperIndicator class="data-[state=completed]:bg-success absolute end-[calc(max(0px,var(--frame-panel-radius))*0.4-8px)] top-[calc(max(0px,var(--frame-panel-radius))*0.2-9px)] size-3.5 shadow-sm ring-1 ring-white/8 not-data-[state=completed]:hidden data-[state=completed]:text-white" />
                        </StepperTrigger>
                    </StepperItem>
                    <StepperItem step=3 class="isolate">
                        <StepperTrigger render=frame_panel_as() class="hover:border-ring/60 data-[state=active]:border-ring/50 data-[state=active]:bg-input/20 data-[state=completed]:border-success data-[state=completed]:from-success/5 data-[state=completed]:to-success/5 min-w-0 gap-2 overflow-visible rounded-(--frame-panel-radius) px-2.5 shadow-none data-[state=completed]:bg-linear-to-b">
                            <IconTile variant=Signal::derive(move || if 3 < current.get() { IconTileVariant::Solid } else { IconTileVariant::Outline }) size=IconTileSize::Xs class=Signal::derive(move || cn!("shadow-xs [--icon-tile-size:--spacing(7)]", if 3 < current.get() { "bg-success text-white ring-1 ring-white/15" } else { "border-ring/30" })) attr:aria-hidden="true">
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
                            <StepperIndicator class="data-[state=completed]:bg-success absolute end-[calc(max(0px,var(--frame-panel-radius))*0.4-8px)] top-[calc(max(0px,var(--frame-panel-radius))*0.2-9px)] size-3.5 shadow-sm ring-1 ring-white/8 not-data-[state=completed]:hidden data-[state=completed]:text-white" />
                        </StepperTrigger>
                    </StepperItem>
                    <StepperItem step=4 class="isolate">
                        <StepperTrigger tabindex=Signal::derive(move || if current.get() > 4 { Some(0) } else { None }) render=frame_panel_as() class="hover:border-ring/60 data-[state=active]:border-ring/50 data-[state=active]:bg-input/20 data-[state=completed]:border-success data-[state=completed]:from-success/5 data-[state=completed]:to-success/5 min-w-0 gap-2 overflow-visible rounded-(--frame-panel-radius) px-2.5 shadow-none data-[state=completed]:bg-linear-to-b">
                            <IconTile variant=Signal::derive(move || if 4 < current.get() { IconTileVariant::Solid } else { IconTileVariant::Outline }) size=IconTileSize::Xs class=Signal::derive(move || cn!("shadow-xs [--icon-tile-size:--spacing(7)]", if 4 < current.get() { "bg-success text-white ring-1 ring-white/15" } else { "border-ring/30" })) attr:aria-hidden="true">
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
                            <StepperIndicator class="data-[state=completed]:bg-success absolute end-[calc(max(0px,var(--frame-panel-radius))*0.4-8px)] top-[calc(max(0px,var(--frame-panel-radius))*0.2-9px)] size-3.5 shadow-sm ring-1 ring-white/8 not-data-[state=completed]:hidden data-[state=completed]:text-white" />
                        </StepperTrigger>
                    </StepperItem>
                </StepperNav>
            </Frame>
            <StepperPanel class="text-center">
                <StepperContent value=1>
                    <p class="text-sm font-medium">"Resolution"</p>
                    <p class="text-muted-foreground text-sm">
                        "Choose a fix: roll back, scale out or patch forward."
                    </p>
                </StepperContent>
                <StepperContent value=2>
                    <p class="text-sm font-medium">"Execute"</p>
                    <p class="text-muted-foreground text-sm">
                        "Roll api-gateway back to v2.14.1 across 6 pods."
                    </p>
                </StepperContent>
                <StepperContent value=3>
                    <p class="text-sm font-medium">"Verify"</p>
                    <p class="text-muted-foreground text-sm">
                        "Watch error rate and p95 latency for 10 minutes."
                    </p>
                </StepperContent>
                <StepperContent value=4>
                    <p class="text-sm font-medium">"Summary"</p>
                    <p class="text-muted-foreground text-sm">
                        "Record the timeline, root cause and follow-ups."
                    </p>
                </StepperContent>
                <StepperContent value=5>
                    <p class="text-sm font-medium">"Incident resolved"</p>
                    <p class="text-muted-foreground text-sm">
                        "Every step is recorded and the incident closed."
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
