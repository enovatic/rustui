use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CStepper19() -> impl IntoView {
    let current = RwSignal::new(2);
    let prev_ref = NodeRef::<leptos::html::Button>::new();
    let next_ref = NodeRef::<leptos::html::Button>::new();
    view! {
        <Stepper value=current on_value_change=move |next| current.set(next) indicators=StepIndicators::default().completed(|| view! {
                <IconTile variant=IconTileVariant::Frame size=IconTileSize::Sm class="bg-success/20 after:bg-success in-focus-visible:ring-ring/50 border-transparent text-white [--icon-tile-size:--spacing(8.5)] after:border-white/8 after:shadow-sm in-focus-visible:ring-3" attr:aria-hidden="true">
                    <Icon icon=lucide::CHECK_ICON />
                </IconTile>
            }).inactive(|| view! {
                <IconTile variant=IconTileVariant::Frame size=IconTileSize::Sm class="bg-input/50 after:bg-background after:border-ring/30 in-focus-visible:ring-ring/50 border-transparent [--icon-tile-size:--spacing(8.5)] after:shadow-sm in-focus-visible:ring-3" attr:aria-hidden="true">
                    <svg viewBox="0 0 16 16" fill="none" stroke-width="1.6" inner_html={r##"<circle cx="8" cy="8" r="7" pathLength="44" stroke-dasharray="3 1" class="stroke-ring/50" />"##} />
                </IconTile>
            }).loading(|| view! {
                <IconTile variant=IconTileVariant::Frame size=IconTileSize::Sm class="bg-input/50 after:bg-background after:border-ring/30 in-focus-visible:ring-ring/50 border-transparent [--icon-tile-size:--spacing(8.5)] after:shadow-sm in-focus-visible:ring-3" attr:aria-hidden="true">
                    <svg viewBox="0 0 16 16" fill="none" stroke-width="1.6" inner_html={r##"<circle cx="8" cy="8" r="7" pathLength="44" stroke-dasharray="3 1" class="stroke-ring/50" /><circle cx="8" cy="8" r="7" pathLength="44" stroke-dasharray="17 27" stroke-dashoffset="14.4" class="stroke-success origin-center motion-safe:animate-spin" />"##} />
                </IconTile>
            }) class="@container max-w-175" attr:aria-label="Resolution steps">
            <Frame variant=FrameVariant::Ghost spacing=FrameSpacing::Sm class="bg-muted dark:bg-input/50">
                <FrameHeader class="px-2.75 py-1">
                    <StepperNav>
                        <StepperItem step=1 loading=true class="min-w-0 not-last:flex-auto">
                            <StepperTrigger class="min-w-0 gap-2 focus-visible:ring-0">
                                <StepperIndicator class="size-8.5 overflow-visible bg-transparent data-[state=active]:bg-transparent data-[state=completed]:bg-transparent" />
                                <div class="flex min-w-0 flex-col text-start @max-xl:sr-only">
                                    <StepperTitle class="truncate leading-5">
                                        "Choose Resolution"
                                    </StepperTitle>
                                    <StepperDescription class="truncate text-xs">
                                        "Pick one of the resolution options"
                                    </StepperDescription>
                                    {move || (1 < current.get()).then(|| view! {
                                            <span class="sr-only">", completed"</span>
                                    })}
                                    {move || (current.get() == 1).then(|| view! {
                                            <span class="sr-only">", in progress"</span>
                                    })}
                                </div>
                            </StepperTrigger>
                            <span class="flex flex-1 justify-center px-1.5">
                                <Icon icon=lucide::MOVE_RIGHT_ICON decorative=false class="text-ring/80 size-3.5 shrink-0 rtl:rotate-180" attr:aria-hidden="true" />
                            </span>
                        </StepperItem>
                        <StepperItem step=2 loading=true class="min-w-0 not-last:flex-auto">
                            <StepperTrigger class="min-w-0 gap-2 focus-visible:ring-0">
                                <StepperIndicator class="size-8.5 overflow-visible bg-transparent data-[state=active]:bg-transparent data-[state=completed]:bg-transparent" />
                                <div class="flex min-w-0 flex-col text-start @max-xl:sr-only">
                                    <StepperTitle class="truncate leading-5">
                                        "Execute Resolution"
                                    </StepperTitle>
                                    <StepperDescription class="truncate text-xs">
                                        "Verify details and proceed"
                                    </StepperDescription>
                                    {move || (2 < current.get()).then(|| view! {
                                            <span class="sr-only">", completed"</span>
                                    })}
                                    {move || (current.get() == 2).then(|| view! {
                                            <span class="sr-only">", in progress"</span>
                                    })}
                                </div>
                            </StepperTrigger>
                            <span class="flex flex-1 justify-center px-1.5">
                                <Icon icon=lucide::MOVE_RIGHT_ICON decorative=false class="text-ring/80 size-3.5 shrink-0 rtl:rotate-180" attr:aria-hidden="true" />
                            </span>
                        </StepperItem>
                        <StepperItem step=3 loading=true class="min-w-0 not-last:flex-auto">
                            <StepperTrigger tabindex=Signal::derive(move || if current.get() > 3 { Some(0) } else { None }) class="min-w-0 gap-2 focus-visible:ring-0">
                                <StepperIndicator class="size-8.5 overflow-visible bg-transparent data-[state=active]:bg-transparent data-[state=completed]:bg-transparent" />
                                <div class="flex min-w-0 flex-col text-start @max-xl:sr-only">
                                    <StepperTitle class="truncate leading-5">
                                        "Resolution Summary"
                                    </StepperTitle>
                                    <StepperDescription class="truncate text-xs">
                                        "View actions taken"
                                    </StepperDescription>
                                    {move || (3 < current.get()).then(|| view! {
                                            <span class="sr-only">", completed"</span>
                                    })}
                                    {move || (current.get() == 3).then(|| view! {
                                            <span class="sr-only">", in progress"</span>
                                    })}
                                </div>
                            </StepperTrigger>
                        </StepperItem>
                    </StepperNav>
                </FrameHeader>
                <FramePanel class="py-11 shadow-none">
                    <StepperPanel>
                        <StepperContent value=1>
                            <Empty class="p-0">
                                <EmptyHeader>
                                    <EmptyDescription class="text-sm">
                                        "Resolution options appear here"
                                    </EmptyDescription>
                                </EmptyHeader>
                            </Empty>
                        </StepperContent>
                        <StepperContent value=2>
                            <Empty class="p-0">
                                <EmptyHeader>
                                    <EmptyDescription class="text-sm">
                                        "Details to verify appear here"
                                    </EmptyDescription>
                                </EmptyHeader>
                            </Empty>
                        </StepperContent>
                        <StepperContent value=3>
                            <Empty class="p-0">
                                <EmptyHeader>
                                    <EmptyDescription class="text-sm">
                                        "Actions taken appear here"
                                    </EmptyDescription>
                                </EmptyHeader>
                            </Empty>
                        </StepperContent>
                        <StepperContent value=4>
                            <Empty class="p-0">
                                <EmptyHeader>
                                    <EmptyDescription class="text-sm">"Resolution complete"</EmptyDescription>
                                </EmptyHeader>
                            </Empty>
                        </StepperContent>
                    </StepperPanel>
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
                </FramePanel>
            </Frame>
        </Stepper>
    }
}
