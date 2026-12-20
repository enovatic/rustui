use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CStepper31() -> impl IntoView {
    let current = RwSignal::new(2);
    let prev_ref = NodeRef::<leptos::html::Button>::new();
    let next_ref = NodeRef::<leptos::html::Button>::new();
    let row_ref = NodeRef::<leptos::html::Div>::new();
    keep_tab_in_view(row_ref, current);
    view! {
        <Stepper value=current on_value_change=move |next| current.set(next) class="flex max-w-4xl flex-col gap-6" attr:aria-label="Incident resolution">
            <div class="@container relative -m-1 overflow-x-auto p-1" node_ref=row_ref>
                <StepperNav class="flex min-w-max justify-center gap-4">
                    <StepperItem step=1 class="gap-4 not-last:flex-none">
                        <StepperTrigger class="gap-2 focus-visible:ring-0">
                            <StepperIndicator class="size-8.5 overflow-visible bg-transparent data-[state=active]:bg-transparent data-[state=completed]:bg-transparent">
                                <IconTile variant=IconTileVariant::Frame size=IconTileSize::Sm class="bg-input/40 text-ring/80 after:bg-background after:border-ring/30 in-focus-visible:ring-ring/50 group-data-[state=active]/step:bg-input/60 group-data-[state=active]/step:text-foreground group-data-[state=completed]/step:bg-success/20 group-data-[state=completed]/step:after:bg-success border-transparent [--icon-tile-icon-size:--spacing(3.5)] [--icon-tile-size:--spacing(8.5)] group-data-[state=completed]/step:text-white after:shadow-sm group-data-[state=completed]/step:after:border-white/8 in-focus-visible:ring-3" attr:aria-hidden="true">
                                    <Icon icon=lucide::LIST_CHECKS_ICON />
                                </IconTile>
                            </StepperIndicator>
                            <div class="flex flex-col gap-1 text-start whitespace-nowrap @max-4xl:sr-only">
                                <StepperTitle class="data-[state=inactive]:text-muted-foreground">
                                    "Choose Resolution"
                                </StepperTitle>
                                <StepperDescription class="text-xs">
                                    "Step "
                                    {"1"}
                                </StepperDescription>
                                {move || (1 < current.get()).then(|| view! {
                                        <span class="sr-only">", completed"</span>
                                })}
                            </div>
                        </StepperTrigger>
                        <Icon icon=lucide::CHEVRON_RIGHT_ICON decorative=false class="text-ring/80 size-3.5 shrink-0 rtl:rotate-180" attr:aria-hidden="true" />
                    </StepperItem>
                    <StepperItem step=2 class="gap-4 not-last:flex-none">
                        <StepperTrigger class="gap-2 focus-visible:ring-0">
                            <StepperIndicator class="size-8.5 overflow-visible bg-transparent data-[state=active]:bg-transparent data-[state=completed]:bg-transparent">
                                <IconTile variant=IconTileVariant::Frame size=IconTileSize::Sm class="bg-input/40 text-ring/80 after:bg-background after:border-ring/30 in-focus-visible:ring-ring/50 group-data-[state=active]/step:bg-input/60 group-data-[state=active]/step:text-foreground group-data-[state=completed]/step:bg-success/20 group-data-[state=completed]/step:after:bg-success border-transparent [--icon-tile-icon-size:--spacing(3.5)] [--icon-tile-size:--spacing(8.5)] group-data-[state=completed]/step:text-white after:shadow-sm group-data-[state=completed]/step:after:border-white/8 in-focus-visible:ring-3" attr:aria-hidden="true">
                                    <Icon icon=lucide::WORKFLOW_ICON />
                                </IconTile>
                            </StepperIndicator>
                            <div class="flex flex-col gap-1 text-start whitespace-nowrap @max-4xl:sr-only">
                                <StepperTitle class="data-[state=inactive]:text-muted-foreground">
                                    "Execute Resolution"
                                </StepperTitle>
                                <StepperDescription class="text-xs">
                                    "Step "
                                    {"2"}
                                </StepperDescription>
                                {move || (2 < current.get()).then(|| view! {
                                        <span class="sr-only">", completed"</span>
                                })}
                            </div>
                        </StepperTrigger>
                        <Icon icon=lucide::CHEVRON_RIGHT_ICON decorative=false class="text-ring/80 size-3.5 shrink-0 rtl:rotate-180" attr:aria-hidden="true" />
                    </StepperItem>
                    <StepperItem step=3 class="gap-4 not-last:flex-none">
                        <StepperTrigger class="gap-2 focus-visible:ring-0">
                            <StepperIndicator class="size-8.5 overflow-visible bg-transparent data-[state=active]:bg-transparent data-[state=completed]:bg-transparent">
                                <IconTile variant=IconTileVariant::Frame size=IconTileSize::Sm class="bg-input/40 text-ring/80 after:bg-background after:border-ring/30 in-focus-visible:ring-ring/50 group-data-[state=active]/step:bg-input/60 group-data-[state=active]/step:text-foreground group-data-[state=completed]/step:bg-success/20 group-data-[state=completed]/step:after:bg-success border-transparent [--icon-tile-icon-size:--spacing(3.5)] [--icon-tile-size:--spacing(8.5)] group-data-[state=completed]/step:text-white after:shadow-sm group-data-[state=completed]/step:after:border-white/8 in-focus-visible:ring-3" attr:aria-hidden="true">
                                    <Icon icon=lucide::CLIPBOARD_CHECK_ICON />
                                </IconTile>
                            </StepperIndicator>
                            <div class="flex flex-col gap-1 text-start whitespace-nowrap @max-4xl:sr-only">
                                <StepperTitle class="data-[state=inactive]:text-muted-foreground">
                                    "Verify Outcome"
                                </StepperTitle>
                                <StepperDescription class="text-xs">
                                    "Step "
                                    {"3"}
                                </StepperDescription>
                                {move || (3 < current.get()).then(|| view! {
                                        <span class="sr-only">", completed"</span>
                                })}
                            </div>
                        </StepperTrigger>
                        <Icon icon=lucide::CHEVRON_RIGHT_ICON decorative=false class="text-ring/80 size-3.5 shrink-0 rtl:rotate-180" attr:aria-hidden="true" />
                    </StepperItem>
                    <StepperItem step=4 class="gap-4 not-last:flex-none">
                        <StepperTrigger tabindex=Signal::derive(move || if current.get() > 4 { Some(0) } else { None }) class="gap-2 focus-visible:ring-0">
                            <StepperIndicator class="size-8.5 overflow-visible bg-transparent data-[state=active]:bg-transparent data-[state=completed]:bg-transparent">
                                <IconTile variant=IconTileVariant::Frame size=IconTileSize::Sm class="bg-input/40 text-ring/80 after:bg-background after:border-ring/30 in-focus-visible:ring-ring/50 group-data-[state=active]/step:bg-input/60 group-data-[state=active]/step:text-foreground group-data-[state=completed]/step:bg-success/20 group-data-[state=completed]/step:after:bg-success border-transparent [--icon-tile-icon-size:--spacing(3.5)] [--icon-tile-size:--spacing(8.5)] group-data-[state=completed]/step:text-white after:shadow-sm group-data-[state=completed]/step:after:border-white/8 in-focus-visible:ring-3" attr:aria-hidden="true">
                                    <Icon icon=lucide::SCROLL_TEXT_ICON />
                                </IconTile>
                            </StepperIndicator>
                            <div class="flex flex-col gap-1 text-start whitespace-nowrap @max-4xl:sr-only">
                                <StepperTitle class="data-[state=inactive]:text-muted-foreground">
                                    "Resolution Summary"
                                </StepperTitle>
                                <StepperDescription class="text-xs">
                                    "Step "
                                    {"4"}
                                </StepperDescription>
                                {move || (4 < current.get()).then(|| view! {
                                        <span class="sr-only">", completed"</span>
                                })}
                            </div>
                        </StepperTrigger>
                    </StepperItem>
                </StepperNav>
            </div>
            <StepperPanel class="text-center">
                <StepperContent value=1>
                    <p class="text-sm font-medium">"Choose Resolution"</p>
                    <p class="text-muted-foreground text-sm">
                        "Pick a fix: roll back, scale out or patch forward."
                    </p>
                </StepperContent>
                <StepperContent value=2>
                    <p class="text-sm font-medium">"Execute Resolution"</p>
                    <p class="text-muted-foreground text-sm">
                        "Rolling back api-gateway to v2.14.1 across 6 pods."
                    </p>
                </StepperContent>
                <StepperContent value=3>
                    <p class="text-sm font-medium">"Verify Outcome"</p>
                    <p class="text-muted-foreground text-sm">
                        "Watching error rate and p95 latency for 10 minutes."
                    </p>
                </StepperContent>
                <StepperContent value=4>
                    <p class="text-sm font-medium">"Resolution Summary"</p>
                    <p class="text-muted-foreground text-sm">
                        "Timeline, root cause and follow-ups for the postmortem."
                    </p>
                </StepperContent>
                <StepperContent value=5>
                    <p class="text-sm font-medium">"Incident resolved"</p>
                    <p class="text-muted-foreground text-sm">
                        "The postmortem is filed and the incident closed."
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
