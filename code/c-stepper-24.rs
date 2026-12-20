use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CStepper24() -> impl IntoView {
    let current = RwSignal::new(2);
    let prev_ref = NodeRef::<leptos::html::Button>::new();
    let next_ref = NodeRef::<leptos::html::Button>::new();
    view! {
        <Stepper value=current on_value_change=move |next| current.set(next) orientation=Orientation::Vertical indicators=StepIndicators::default().completed(|| view! {
                <span class="border-success bg-success/10 text-success flex size-4 items-center justify-center rounded-full border">
                    <Icon icon=lucide::CHECK_ICON decorative=false class="size-3" attr:aria-hidden="true" />
                    <span class="sr-only">"Completed"</span>
                </span>
            }).inactive(|| view! {
                <span class="relative block size-3.5">
                    <span class="border-ring/50 absolute -inset-[0.8px] rounded-full border-[1.6px] mask-[repeating-conic-gradient(from_36deg,#000_0_calc(270deg/11),transparent_0_calc(360deg/11))]" />
                </span>
            }).loading(|| view! {
                <span class="relative block size-3.5">
                    <span class="border-ring/50 absolute -inset-[0.8px] rounded-full border-[1.6px] mask-[repeating-conic-gradient(from_36deg,#000_0_calc(270deg/11),transparent_0_calc(360deg/11))]" />
                    <span class="absolute -inset-[0.8px] rounded-full border-[1.6px] border-blue-500 mask-[conic-gradient(from_-28deg,#000_139deg,transparent_0)] motion-safe:animate-spin" />
                    <span class="sr-only">"In progress"</span>
                </span>
            }) class="max-w-115" attr:aria-label="Incident resolution">
            <div class="flex flex-col gap-6">
                <StepperNav class="w-full">
                    <Frame variant=FrameVariant::Ghost spacing=FrameSpacing::Xs stacked=true>
                        <FramePanel class="hover:bg-muted has-data-[state=active]:bg-muted has-focus-visible:ring-ring/50 has-focus-visible:ring-3 has-focus-visible:ring-inset">
                            <StepperItem step=1 loading=true>
                                <StepperTrigger class="w-full gap-2 text-start after:absolute after:inset-0 focus-visible:ring-0">
                                    <IconTile variant=IconTileVariant::Frame size=IconTileSize::Sm class="bg-input/50 text-muted-foreground group-data-[state=active]/step:bg-input group-data-[state=completed]/step:bg-success/20 after:border-ring/30 after:bg-background group-data-[state=completed]/step:after:bg-success border-transparent [--icon-tile-icon-size:--spacing(3.5)] [--icon-tile-size:--spacing(8.5)] group-data-[state=active]/step:text-blue-500 group-data-[state=completed]/step:text-white after:shadow-sm group-data-[state=completed]/step:after:border-white/8" attr:aria-hidden="true">
                                        <Icon icon=lucide::LIST_CHECKS_ICON />
                                    </IconTile>
                                    <div class="flex min-w-0 flex-1 flex-col gap-1">
                                        <StepperTitle>"Choose Resolution"</StepperTitle>
                                        <StepperDescription class="text-xs">
                                            "Pick one of the resolution options"
                                        </StepperDescription>
                                    </div>
                                    <StepperIndicator class="size-3.5 overflow-visible bg-transparent data-[state=active]:bg-transparent data-[state=completed]:size-4 data-[state=completed]:bg-transparent" />
                                </StepperTrigger>
                            </StepperItem>
                        </FramePanel>
                        <FramePanel class="hover:bg-muted has-data-[state=active]:bg-muted has-focus-visible:ring-ring/50 has-focus-visible:ring-3 has-focus-visible:ring-inset">
                            <StepperItem step=2 loading=true>
                                <StepperTrigger class="w-full gap-2 text-start after:absolute after:inset-0 focus-visible:ring-0">
                                    <IconTile variant=IconTileVariant::Frame size=IconTileSize::Sm class="bg-input/50 text-muted-foreground group-data-[state=active]/step:bg-input group-data-[state=completed]/step:bg-success/20 after:border-ring/30 after:bg-background group-data-[state=completed]/step:after:bg-success border-transparent [--icon-tile-icon-size:--spacing(3.5)] [--icon-tile-size:--spacing(8.5)] group-data-[state=active]/step:text-blue-500 group-data-[state=completed]/step:text-white after:shadow-sm group-data-[state=completed]/step:after:border-white/8" attr:aria-hidden="true">
                                        <Icon icon=lucide::WORKFLOW_ICON />
                                    </IconTile>
                                    <div class="flex min-w-0 flex-1 flex-col gap-1">
                                        <StepperTitle>"Execute Resolution"</StepperTitle>
                                        <StepperDescription class="text-xs">
                                            "Verify details and proceed"
                                        </StepperDescription>
                                    </div>
                                    <StepperIndicator class="size-3.5 overflow-visible bg-transparent data-[state=active]:bg-transparent data-[state=completed]:size-4 data-[state=completed]:bg-transparent" />
                                </StepperTrigger>
                            </StepperItem>
                        </FramePanel>
                        <FramePanel class="hover:bg-muted has-data-[state=active]:bg-muted has-focus-visible:ring-ring/50 has-focus-visible:ring-3 has-focus-visible:ring-inset">
                            <StepperItem step=3 loading=true>
                                <StepperTrigger class="w-full gap-2 text-start after:absolute after:inset-0 focus-visible:ring-0">
                                    <IconTile variant=IconTileVariant::Frame size=IconTileSize::Sm class="bg-input/50 text-muted-foreground group-data-[state=active]/step:bg-input group-data-[state=completed]/step:bg-success/20 after:border-ring/30 after:bg-background group-data-[state=completed]/step:after:bg-success border-transparent [--icon-tile-icon-size:--spacing(3.5)] [--icon-tile-size:--spacing(8.5)] group-data-[state=active]/step:text-blue-500 group-data-[state=completed]/step:text-white after:shadow-sm group-data-[state=completed]/step:after:border-white/8" attr:aria-hidden="true">
                                        <Icon icon=lucide::CLIPBOARD_CHECK_ICON />
                                    </IconTile>
                                    <div class="flex min-w-0 flex-1 flex-col gap-1">
                                        <StepperTitle>"Verify Outcome"</StepperTitle>
                                        <StepperDescription class="text-xs">
                                            "Confirm the issue is resolved"
                                        </StepperDescription>
                                    </div>
                                    <StepperIndicator class="size-3.5 overflow-visible bg-transparent data-[state=active]:bg-transparent data-[state=completed]:size-4 data-[state=completed]:bg-transparent" />
                                </StepperTrigger>
                            </StepperItem>
                        </FramePanel>
                        <FramePanel class="hover:bg-muted has-data-[state=active]:bg-muted has-focus-visible:ring-ring/50 has-focus-visible:ring-3 has-focus-visible:ring-inset">
                            <StepperItem step=4 loading=true>
                                <StepperTrigger tabindex=Signal::derive(move || if current.get() > 4 { Some(0) } else { None }) class="w-full gap-2 text-start after:absolute after:inset-0 focus-visible:ring-0">
                                    <IconTile variant=IconTileVariant::Frame size=IconTileSize::Sm class="bg-input/50 text-muted-foreground group-data-[state=active]/step:bg-input group-data-[state=completed]/step:bg-success/20 after:border-ring/30 after:bg-background group-data-[state=completed]/step:after:bg-success border-transparent [--icon-tile-icon-size:--spacing(3.5)] [--icon-tile-size:--spacing(8.5)] group-data-[state=active]/step:text-blue-500 group-data-[state=completed]/step:text-white after:shadow-sm group-data-[state=completed]/step:after:border-white/8" attr:aria-hidden="true">
                                        <Icon icon=lucide::SCROLL_TEXT_ICON />
                                    </IconTile>
                                    <div class="flex min-w-0 flex-1 flex-col gap-1">
                                        <StepperTitle>"Resolution Summary"</StepperTitle>
                                        <StepperDescription class="text-xs">
                                            "View actions taken"
                                        </StepperDescription>
                                    </div>
                                    <StepperIndicator class="size-3.5 overflow-visible bg-transparent data-[state=active]:bg-transparent data-[state=completed]:size-4 data-[state=completed]:bg-transparent" />
                                </StepperTrigger>
                            </StepperItem>
                        </FramePanel>
                    </Frame>
                </StepperNav>
                <div class="flex flex-col gap-3 text-start">
                    <StepperPanel>
                        <StepperContent value=1>
                            <p class="text-muted-foreground text-xs">
                                "Step "
                                {"1"}
                                {" of "}
                                {"4"}
                            </p>
                            <p class="text-sm font-medium">"Choose Resolution"</p>
                            <p class="text-muted-foreground text-sm">
                                "Comparing 3 fixes by risk and time to recover."
                            </p>
                        </StepperContent>
                        <StepperContent value=2>
                            <p class="text-muted-foreground text-xs">
                                "Step "
                                {"2"}
                                {" of "}
                                {"4"}
                            </p>
                            <p class="text-sm font-medium">"Execute Resolution"</p>
                            <p class="text-muted-foreground text-sm">
                                "Rolling back api-gateway to v2.14.1 on 6 pods."
                            </p>
                        </StepperContent>
                        <StepperContent value=3>
                            <p class="text-muted-foreground text-xs">
                                "Step "
                                {"3"}
                                {" of "}
                                {"4"}
                            </p>
                            <p class="text-sm font-medium">"Verify Outcome"</p>
                            <p class="text-muted-foreground text-sm">
                                "Watching error rate and latency for 10 minutes."
                            </p>
                        </StepperContent>
                        <StepperContent value=4>
                            <p class="text-muted-foreground text-xs">
                                "Step "
                                {"4"}
                                {" of "}
                                {"4"}
                            </p>
                            <p class="text-sm font-medium">"Resolution Summary"</p>
                            <p class="text-muted-foreground text-sm">
                                "Writing up the timeline and every action taken."
                            </p>
                        </StepperContent>
                        <StepperContent value=5>
                            <p class="text-muted-foreground text-xs">
                                "All "
                                {"4"}
                                {" steps done"}
                            </p>
                            <p class="text-sm font-medium">"Incident resolved"</p>
                            <p class="text-muted-foreground text-sm">
                                "Every step is complete and the case can close."
                            </p>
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
