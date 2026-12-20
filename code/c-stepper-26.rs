use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CStepper26() -> impl IntoView {
    let current = RwSignal::new(2);
    let prev_ref = NodeRef::<leptos::html::Button>::new();
    let next_ref = NodeRef::<leptos::html::Button>::new();
    view! {
        <Stepper value=current on_value_change=move |next| current.set(next) indicators=StepIndicators::default().completed(|| view! {
                <Icon icon=lucide::CHECK_ICON decorative=false stroke_width="3.36" class="size-2.5" attr:aria-hidden="true" />
            }).inactive(|| view! {
                <svg viewBox="0 0 16 16" fill="none" aria-hidden="true" class=cn!("size-4") inner_html={r##"<circle cx="8" cy="8" r="4.45" stroke="currentColor" stroke-width="1.6" stroke-dasharray="3 1" pathLength="28" />"##} />
            }).loading(|| view! {
                <svg viewBox="0 0 16 16" fill="none" aria-hidden="true" class=cn!("size-4", "motion-safe:animate-spin") inner_html={r##"<circle cx="8" cy="8" r="4.45" stroke="currentColor" stroke-width="1.6" stroke-dasharray="3 1" pathLength="28" />"##} />
            }) class="@container max-w-200" attr:aria-label="Shipment tracking">
            <StepperNav>
                <StepperItem step=1 loading=true class="min-w-0 flex-1 items-stretch">
                    <StepperTrigger class="w-full flex-col gap-4">
                        <StepperDescription class="text-xs whitespace-nowrap @max-lg:sr-only">
                            {move || if 1 <= current.get() { view! {
                                        "10:52AM"
                                }.into_any() } else { view! {
                                        <span aria-hidden="true">"--"</span>
                            }.into_any() }}
                        </StepperDescription>
                        <span class="flex h-1 w-full items-center gap-0.75">
                            <span class="bg-ring/20 flex h-full flex-1 group-first/step:rounded-s-full">
                                <span class="group-data-[state=active]/step:bg-foreground flex-1 rounded-s-full" />
                            </span>
                            <StepperIndicator class="bg-ring/20 text-ring data-[state=active]:bg-foreground data-[state=active]:text-background data-[state=completed]:bg-ring/20 data-[state=completed]:text-ring size-4" />
                            <span class="bg-ring/20 flex h-full flex-1 group-last/step:rounded-e-full">
                                <span class="group-data-[state=active]/step:bg-foreground flex-1 rounded-e-full" />
                            </span>
                        </span>
                        <StepperTitle class="mx-1 data-[state=active]:font-semibold @max-lg:sr-only">
                            "Goods Loaded"
                        </StepperTitle>
                        {move || (1 < current.get()).then(|| view! {
                                <span class="sr-only">", completed"</span>
                        })}
                        {move || (current.get() == 1).then(|| view! {
                                <span class="sr-only">", in progress"</span>
                        })}
                    </StepperTrigger>
                </StepperItem>
                <StepperItem step=2 loading=true class="min-w-0 flex-1 items-stretch">
                    <StepperTrigger class="w-full flex-col gap-4">
                        <StepperDescription class="text-xs whitespace-nowrap @max-lg:sr-only">
                            {move || if 2 <= current.get() { view! {
                                        "11:09AM"
                                }.into_any() } else { view! {
                                        <span aria-hidden="true">"--"</span>
                            }.into_any() }}
                        </StepperDescription>
                        <span class="flex h-1 w-full items-center gap-0.75">
                            <span class="bg-ring/20 flex h-full flex-1 group-first/step:rounded-s-full">
                                <span class="group-data-[state=active]/step:bg-foreground flex-1 rounded-s-full" />
                            </span>
                            <StepperIndicator class="bg-ring/20 text-ring data-[state=active]:bg-foreground data-[state=active]:text-background data-[state=completed]:bg-ring/20 data-[state=completed]:text-ring size-4" />
                            <span class="bg-ring/20 flex h-full flex-1 group-last/step:rounded-e-full">
                                <span class="group-data-[state=active]/step:bg-foreground flex-1 rounded-e-full" />
                            </span>
                        </span>
                        <StepperTitle class="mx-1 data-[state=active]:font-semibold @max-lg:sr-only">
                            "Checkpoint 1"
                        </StepperTitle>
                        {move || (2 < current.get()).then(|| view! {
                                <span class="sr-only">", completed"</span>
                        })}
                        {move || (current.get() == 2).then(|| view! {
                                <span class="sr-only">", in progress"</span>
                        })}
                    </StepperTrigger>
                </StepperItem>
                <StepperItem step=3 loading=true class="min-w-0 flex-1 items-stretch">
                    <StepperTrigger class="w-full flex-col gap-4">
                        <StepperDescription class="text-xs whitespace-nowrap @max-lg:sr-only">
                            {move || if 3 <= current.get() { view! {
                                        "1:06PM"
                                }.into_any() } else { view! {
                                        <span aria-hidden="true">"--"</span>
                            }.into_any() }}
                        </StepperDescription>
                        <span class="flex h-1 w-full items-center gap-0.75">
                            <span class="bg-ring/20 flex h-full flex-1 group-first/step:rounded-s-full">
                                <span class="group-data-[state=active]/step:bg-foreground flex-1 rounded-s-full" />
                            </span>
                            <StepperIndicator class="bg-ring/20 text-ring data-[state=active]:bg-foreground data-[state=active]:text-background data-[state=completed]:bg-ring/20 data-[state=completed]:text-ring size-4" />
                            <span class="bg-ring/20 flex h-full flex-1 group-last/step:rounded-e-full">
                                <span class="group-data-[state=active]/step:bg-foreground flex-1 rounded-e-full" />
                            </span>
                        </span>
                        <StepperTitle class="mx-1 data-[state=active]:font-semibold @max-lg:sr-only">
                            "Checkpoint 2"
                        </StepperTitle>
                        {move || (3 < current.get()).then(|| view! {
                                <span class="sr-only">", completed"</span>
                        })}
                        {move || (current.get() == 3).then(|| view! {
                                <span class="sr-only">", in progress"</span>
                        })}
                    </StepperTrigger>
                </StepperItem>
                <StepperItem step=4 loading=true class="min-w-0 flex-1 items-stretch">
                    <StepperTrigger tabindex=Signal::derive(move || if current.get() > 4 { Some(0) } else { None }) class="w-full flex-col gap-4">
                        <StepperDescription class="text-xs whitespace-nowrap @max-lg:sr-only">
                            {move || if 4 <= current.get() { view! {
                                        "2:15PM"
                                }.into_any() } else { view! {
                                        <span aria-hidden="true">"--"</span>
                            }.into_any() }}
                        </StepperDescription>
                        <span class="flex h-1 w-full items-center gap-0.75">
                            <span class="bg-ring/20 flex h-full flex-1 group-first/step:rounded-s-full">
                                <span class="group-data-[state=active]/step:bg-foreground flex-1 rounded-s-full" />
                            </span>
                            <StepperIndicator class="bg-ring/20 text-ring data-[state=active]:bg-foreground data-[state=active]:text-background data-[state=completed]:bg-ring/20 data-[state=completed]:text-ring size-4" />
                            <span class="bg-ring/20 flex h-full flex-1 group-last/step:rounded-e-full">
                                <span class="group-data-[state=active]/step:bg-foreground flex-1 rounded-e-full" />
                            </span>
                        </span>
                        <StepperTitle class="mx-1 data-[state=active]:font-semibold @max-lg:sr-only">
                            "Delivery"
                        </StepperTitle>
                        {move || (4 < current.get()).then(|| view! {
                                <span class="sr-only">", completed"</span>
                        })}
                        {move || (current.get() == 4).then(|| view! {
                                <span class="sr-only">", in progress"</span>
                        })}
                    </StepperTrigger>
                </StepperItem>
            </StepperNav>
            <div class="mt-6 flex flex-col gap-3 text-center">
                <StepperPanel>
                    <StepperContent value=1>
                        <p class="text-sm font-medium">"Goods Loaded"</p>
                        <p class="text-muted-foreground text-sm">
                            "18 pallets scanned and sealed at the Rotterdam depot."
                        </p>
                    </StepperContent>
                    <StepperContent value=2>
                        <p class="text-sm font-medium">"Checkpoint 1"</p>
                        <p class="text-muted-foreground text-sm">
                            "Cleared the A15 weigh station, running on schedule."
                        </p>
                    </StepperContent>
                    <StepperContent value=3>
                        <p class="text-sm font-medium">"Checkpoint 2"</p>
                        <p class="text-muted-foreground text-sm">
                            "Crossed into Germany at Venlo, about an hour out."
                        </p>
                    </StepperContent>
                    <StepperContent value=4>
                        <p class="text-sm font-medium">"Delivery"</p>
                        <p class="text-muted-foreground text-sm">
                            "Dock 4 at the Duisburg warehouse, signature required."
                        </p>
                    </StepperContent>
                    <StepperContent value=5>
                        <p class="text-sm font-medium">"Delivered"</p>
                        <p class="text-muted-foreground text-sm">
                            "Signed for at dock 4 of the Duisburg warehouse."
                        </p>
                    </StepperContent>
                </StepperPanel>
                <div class="flex justify-center gap-2">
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
        </Stepper>
    }
}
