use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CStepper27() -> impl IntoView {
    let current = RwSignal::new(3);
    let prev_ref = NodeRef::<leptos::html::Button>::new();
    let next_ref = NodeRef::<leptos::html::Button>::new();
    view! {
        <Stepper value=current on_value_change=move |next| current.set(next) indicators=StepIndicators::default().completed(|| view! {
                <span class="bg-foreground text-background flex size-4 items-center justify-center rounded-full">
                    <Icon icon=lucide::CHECK_ICON decorative=false stroke_width="3.36" class="size-2.5" attr:aria-hidden="true" />
                </span>
            }).inactive(|| view! {
                <span class="bg-ring/40 text-background flex size-4 rounded-full">
                    <svg viewBox="0 0 16 16" fill="none" aria-hidden="true" class=cn!("size-4") inner_html={r##"<circle cx="8" cy="8" r="4.5" stroke="currentColor" stroke-width="1.6" stroke-dasharray="3 1" pathLength="28" />"##} />
                </span>
            }).loading(|| view! {
                <span class="bg-ring/40 text-background flex size-4 rounded-full">
                    <svg viewBox="0 0 16 16" fill="none" aria-hidden="true" class=cn!("size-4", "motion-safe:animate-spin") inner_html={r##"<circle cx="8" cy="8" r="4.5" stroke="currentColor" stroke-width="1.6" stroke-dasharray="3 1" pathLength="28" />"##} />
                </span>
            }) class="@container max-w-200" attr:aria-label="Shipment progress">
            <StepperNav class="isolate">
                <StepperItem step=1 loading=true class="relative min-w-0 flex-1 items-stretch">
                    <StepperSeparator class=Signal::derive(move || cn!("from-ring/30 to-ring/30 data-[state=completed]:from-ring/40 pointer-events-none absolute inset-x-0 top-7.75 -z-1 m-0 bg-transparent bg-linear-to-r from-50% to-50% mask-[linear-gradient(to_right,transparent_calc(50%_-_0.0625rem),#000_0_calc(50%_+_0.0625rem),transparent_0),radial-gradient(circle,transparent_var(--cutout),#000_0)] mask-intersect mask-size-[0.34375rem_100%,100%_100%] mask-repeat-space [--cutout:0.6875rem] group-data-[orientation=horizontal]/stepper-nav:h-1.5 data-[state=completed]:[--cutout:0rem] @max-lg:-top-px rtl:bg-linear-to-l", if 2 < current.get() { "to-ring/40" } else { "" })) />
                    {move || (current.get() == 2 && !(current.get() > 4)).then(|| view! {
                            <span aria-hidden="true" class="bg-background from-info/40 to-info pointer-events-none absolute start-1/2 -end-1/10 top-7.75 ms-1.75 h-1.5 bg-linear-to-r @max-lg:-top-px rtl:bg-linear-to-l">
                                <svg viewBox="0 0 14 16" class="fill-info absolute -end-1.75 top-1/2 h-4 w-3.5 -translate-y-1/2 rtl:-scale-x-100" inner_html={r##"<path d="M12.4 5.07C14.53 6.47 14.53 9.53 12.4 10.93L5.6 15.4C3.21 16.97 0 15.29 0 12.47V3.53C0 .71 3.21-.97 5.6.6Z" />"##} />
                            </span>
                    })}
                    <StepperTrigger class="relative w-full flex-col gap-4">
                        <StepperDescription class="text-xs whitespace-nowrap @max-lg:sr-only">
                            {move || if 1 < current.get() { "10:52AM" } else { "Est. 10:52AM" }}
                        </StepperDescription>
                        <span class="flex h-1 items-center">
                            <StepperIndicator class="size-4 bg-transparent data-[state=active]:bg-transparent data-[state=completed]:bg-transparent" />
                        </span>
                        <StepperTitle class="mx-1 @max-lg:sr-only">"Goods Loaded"</StepperTitle>
                        {move || (1 < current.get()).then(|| view! {
                                <span class="sr-only">", completed"</span>
                        })}
                    </StepperTrigger>
                </StepperItem>
                <StepperItem step=2 loading=true class="relative min-w-0 flex-1 items-stretch">
                    <StepperSeparator class=Signal::derive(move || cn!("from-ring/30 to-ring/30 data-[state=completed]:from-ring/40 pointer-events-none absolute inset-x-0 top-7.75 -z-1 m-0 bg-transparent bg-linear-to-r from-50% to-50% mask-[linear-gradient(to_right,transparent_calc(50%_-_0.0625rem),#000_0_calc(50%_+_0.0625rem),transparent_0),radial-gradient(circle,transparent_var(--cutout),#000_0)] mask-intersect mask-size-[0.34375rem_100%,100%_100%] mask-repeat-space [--cutout:0.6875rem] group-data-[orientation=horizontal]/stepper-nav:h-1.5 data-[state=completed]:[--cutout:0rem] @max-lg:-top-px rtl:bg-linear-to-l", if 3 < current.get() { "to-ring/40" } else { "" })) />
                    {move || (current.get() == 3 && !(current.get() > 4)).then(|| view! {
                            <span aria-hidden="true" class="bg-background from-info/40 to-info pointer-events-none absolute start-1/2 -end-1/10 top-7.75 ms-1.75 h-1.5 bg-linear-to-r @max-lg:-top-px rtl:bg-linear-to-l">
                                <svg viewBox="0 0 14 16" class="fill-info absolute -end-1.75 top-1/2 h-4 w-3.5 -translate-y-1/2 rtl:-scale-x-100" inner_html={r##"<path d="M12.4 5.07C14.53 6.47 14.53 9.53 12.4 10.93L5.6 15.4C3.21 16.97 0 15.29 0 12.47V3.53C0 .71 3.21-.97 5.6.6Z" />"##} />
                            </span>
                    })}
                    <StepperTrigger class="relative w-full flex-col gap-4">
                        <StepperDescription class="text-xs whitespace-nowrap @max-lg:sr-only">
                            {move || if 2 < current.get() { "11:09AM" } else { "Est. 11:09AM" }}
                        </StepperDescription>
                        <span class="flex h-1 items-center">
                            <StepperIndicator class="size-4 bg-transparent data-[state=active]:bg-transparent data-[state=completed]:bg-transparent" />
                        </span>
                        <StepperTitle class="mx-1 @max-lg:sr-only">"Checkpoint 1"</StepperTitle>
                        {move || (2 < current.get()).then(|| view! {
                                <span class="sr-only">", completed"</span>
                        })}
                    </StepperTrigger>
                </StepperItem>
                <StepperItem step=3 loading=true class="relative min-w-0 flex-1 items-stretch">
                    <StepperSeparator class=Signal::derive(move || cn!("from-ring/30 to-ring/30 data-[state=completed]:from-ring/40 pointer-events-none absolute inset-x-0 top-7.75 -z-1 m-0 bg-transparent bg-linear-to-r from-50% to-50% mask-[linear-gradient(to_right,transparent_calc(50%_-_0.0625rem),#000_0_calc(50%_+_0.0625rem),transparent_0),radial-gradient(circle,transparent_var(--cutout),#000_0)] mask-intersect mask-size-[0.34375rem_100%,100%_100%] mask-repeat-space [--cutout:0.6875rem] group-data-[orientation=horizontal]/stepper-nav:h-1.5 data-[state=completed]:[--cutout:0rem] @max-lg:-top-px rtl:bg-linear-to-l", if 4 < current.get() { "to-ring/40" } else { "" })) />
                    {move || (current.get() == 4 && !(current.get() > 4)).then(|| view! {
                            <span aria-hidden="true" class="bg-background from-info/40 to-info pointer-events-none absolute start-1/2 -end-1/10 top-7.75 ms-1.75 h-1.5 bg-linear-to-r @max-lg:-top-px rtl:bg-linear-to-l">
                                <svg viewBox="0 0 14 16" class="fill-info absolute -end-1.75 top-1/2 h-4 w-3.5 -translate-y-1/2 rtl:-scale-x-100" inner_html={r##"<path d="M12.4 5.07C14.53 6.47 14.53 9.53 12.4 10.93L5.6 15.4C3.21 16.97 0 15.29 0 12.47V3.53C0 .71 3.21-.97 5.6.6Z" />"##} />
                            </span>
                    })}
                    <StepperTrigger class="relative w-full flex-col gap-4">
                        <StepperDescription class="text-xs whitespace-nowrap @max-lg:sr-only">
                            {move || if 3 < current.get() { "11:27AM" } else { "Est. 11:27AM" }}
                        </StepperDescription>
                        <span class="flex h-1 items-center">
                            <StepperIndicator class="size-4 bg-transparent data-[state=active]:bg-transparent data-[state=completed]:bg-transparent" />
                        </span>
                        <StepperTitle class="mx-1 @max-lg:sr-only">"Checkpoint 2"</StepperTitle>
                        {move || (3 < current.get()).then(|| view! {
                                <span class="sr-only">", completed"</span>
                        })}
                    </StepperTrigger>
                </StepperItem>
                <StepperItem step=4 loading=true class="relative min-w-0 flex-1 items-stretch">
                    <StepperSeparator class=Signal::derive(move || cn!("from-ring/30 to-ring/30 data-[state=completed]:from-ring/40 pointer-events-none absolute inset-x-0 top-7.75 -z-1 m-0 bg-transparent bg-linear-to-r from-50% to-50% mask-[linear-gradient(to_right,transparent_calc(50%_-_0.0625rem),#000_0_calc(50%_+_0.0625rem),transparent_0),radial-gradient(circle,transparent_var(--cutout),#000_0)] mask-intersect mask-size-[0.34375rem_100%,100%_100%] mask-repeat-space [--cutout:0.6875rem] group-data-[orientation=horizontal]/stepper-nav:h-1.5 data-[state=completed]:[--cutout:0rem] @max-lg:-top-px rtl:bg-linear-to-l", if 5 < current.get() { "to-ring/40" } else { "" })) />
                    {move || (current.get() == 5 && !(current.get() > 4)).then(|| view! {
                            <span aria-hidden="true" class="bg-background from-info/40 to-info pointer-events-none absolute start-1/2 -end-1/10 top-7.75 ms-1.75 h-1.5 bg-linear-to-r @max-lg:-top-px rtl:bg-linear-to-l">
                                <svg viewBox="0 0 14 16" class="fill-info absolute -end-1.75 top-1/2 h-4 w-3.5 -translate-y-1/2 rtl:-scale-x-100" inner_html={r##"<path d="M12.4 5.07C14.53 6.47 14.53 9.53 12.4 10.93L5.6 15.4C3.21 16.97 0 15.29 0 12.47V3.53C0 .71 3.21-.97 5.6.6Z" />"##} />
                            </span>
                    })}
                    <StepperTrigger tabindex=Signal::derive(move || if current.get() > 4 { Some(0) } else { None }) class="relative w-full flex-col gap-4">
                        <StepperDescription class="text-xs whitespace-nowrap @max-lg:sr-only">
                            {move || if 4 < current.get() { "11:46AM" } else { "ETA 11:46AM" }}
                        </StepperDescription>
                        <span class="flex h-1 items-center">
                            <StepperIndicator class="size-4 bg-transparent data-[state=active]:bg-transparent data-[state=completed]:bg-transparent" />
                        </span>
                        <StepperTitle class="mx-1 @max-lg:sr-only">"Arrival"</StepperTitle>
                        {move || (4 < current.get()).then(|| view! {
                                <span class="sr-only">", completed"</span>
                        })}
                    </StepperTrigger>
                </StepperItem>
            </StepperNav>
            <StepperPanel class="mt-6 text-center">
                <StepperContent value=1>
                    <p class="text-sm font-medium">"Goods Loaded"</p>
                    <p class="text-muted-foreground text-sm">
                        "22 pallets sealed into trailer 4 at the Antwerp depot."
                    </p>
                </StepperContent>
                <StepperContent value=2>
                    <p class="text-sm font-medium">"Checkpoint 1"</p>
                    <p class="text-muted-foreground text-sm">
                        "E19 weigh station at Brecht, axle load check."
                    </p>
                </StepperContent>
                <StepperContent value=3>
                    <p class="text-sm font-medium">"Checkpoint 2"</p>
                    <p class="text-muted-foreground text-sm">
                        "Hazeldonk border post, customs papers pre-filed."
                    </p>
                </StepperContent>
                <StepperContent value=4>
                    <p class="text-sm font-medium">"Arrival"</p>
                    <p class="text-muted-foreground text-sm">
                        "Dock 7 at the Breda warehouse, signature on delivery."
                    </p>
                </StepperContent>
                <StepperContent value=5>
                    <p class="text-sm font-medium">"Arrived"</p>
                    <p class="text-muted-foreground text-sm">
                        "Signed for at dock 7 of the Breda warehouse."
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
