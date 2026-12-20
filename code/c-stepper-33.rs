use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CStepper33() -> impl IntoView {
    let current = RwSignal::new(6);
    let prev_ref = NodeRef::<leptos::html::Button>::new();
    let next_ref = NodeRef::<leptos::html::Button>::new();
    let row_ref = NodeRef::<leptos::html::Div>::new();
    keep_tab_in_view(row_ref, current);
    view! {
        <Stepper value=current on_value_change=move |next| current.set(next) indicators=StepIndicators::default().completed(|| view! {
                <Icon icon=lucide::CHECK_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
            }).inactive(|| view! {
                <span class="relative flex items-center justify-center">
                    <Icon icon=lucide::CIRCLE_DASHED_ICON decorative=false class=cn!("size-3.5") attr:aria-hidden="true" />
                </span>
            }).loading(|| view! {
                <span class="relative flex items-center justify-center">
                    <Icon icon=lucide::CIRCLE_DASHED_ICON decorative=false class=cn!("size-3.5", "motion-safe:animate-spin") attr:aria-hidden="true" />
                    <span class="absolute size-1/6 rounded-full bg-current" />
                </span>
            }) class="@container flex flex-col items-center gap-6" attr:aria-label="Proposal workflow">
            <Frame variant=FrameVariant::Inverse class="border-input/50 relative max-w-full overflow-x-auto rounded-[min(var(--frame-radius),var(--radius-sm))] [--frame-panel-radius:min(var(--frame-radius),var(--radius-sm)_-_2px)] [--frame-px:--spacing(1)] [--frame-py:--spacing(1)]" {..} node_ref=row_ref>
                <StepperNav class="min-w-max gap-1">
                    <StepperItem step=1 loading=true class="not-last:flex-none">
                        <StepperTrigger class="data-[state=completed]:text-success-foreground dark:data-[state=completed]:text-success relative isolate h-7 gap-1.5 ps-1.5 pe-4 [--arrow:--spacing(2)] [--notch:--spacing(2)] group-first/step:ps-2 group-first/step:[--notch:0px] group-last/step:pe-2.5 group-last/step:[--arrow:0px] focus-visible:ring-0 data-[state=active]:text-white">
                            <span aria-hidden="true" class=cn!("absolute -z-10 [--a:calc(var(--arrow)*var(--stretch,1))] [--n:calc(var(--notch)*var(--stretch,1))] [clip-path:polygon(calc(var(--n)*0.26)_0,calc(100%_-_var(--a)*1.29)_0,calc(100%_-_var(--a)*1.04)_calc(var(--a)*0.07),calc(100%_-_var(--a)*0.86)_calc(var(--a)*0.25),calc(100%_-_var(--a)*0.14)_calc(50%_-_var(--a)*0.25),calc(100%_-_var(--a)*0.08)_50%,calc(100%_-_var(--a)*0.14)_calc(50%_+_var(--a)*0.25),calc(100%_-_var(--a)*0.86)_calc(100%_-_var(--a)*0.25),calc(100%_-_var(--a)*1.04)_calc(100%_-_var(--a)*0.07),calc(100%_-_var(--a)*1.29)_100%,calc(var(--n)*0.26)_100%,calc(var(--n)*0.13)_calc(100%_-_var(--n)*0.07),calc(var(--n)*0.13)_calc(100%_-_var(--n)*0.22),calc(var(--n)*0.86)_calc(50%_+_var(--n)*0.25),calc(var(--n)*0.92)_50%,calc(var(--n)*0.86)_calc(50%_-_var(--n)*0.25),calc(var(--n)*0.13)_calc(var(--n)*0.22),calc(var(--n)*0.13)_calc(var(--n)*0.07))] rtl:-scale-x-100", "bg-ring/50 -inset-y-0.5 -start-[calc(var(--notch)*var(--stretch)+--spacing(0.5))] -end-0.5 hidden [--stretch:8/7] group-first/step:rounded-l-[calc(var(--frame-panel-radius)+--spacing(0.5))] group-last/step:rounded-r-[calc(var(--frame-panel-radius)+--spacing(0.5))] in-focus-visible:block") />
                            <span aria-hidden="true" class=cn!("absolute -z-10 [--a:calc(var(--arrow)*var(--stretch,1))] [--n:calc(var(--notch)*var(--stretch,1))] [clip-path:polygon(calc(var(--n)*0.26)_0,calc(100%_-_var(--a)*1.29)_0,calc(100%_-_var(--a)*1.04)_calc(var(--a)*0.07),calc(100%_-_var(--a)*0.86)_calc(var(--a)*0.25),calc(100%_-_var(--a)*0.14)_calc(50%_-_var(--a)*0.25),calc(100%_-_var(--a)*0.08)_50%,calc(100%_-_var(--a)*0.14)_calc(50%_+_var(--a)*0.25),calc(100%_-_var(--a)*0.86)_calc(100%_-_var(--a)*0.25),calc(100%_-_var(--a)*1.04)_calc(100%_-_var(--a)*0.07),calc(100%_-_var(--a)*1.29)_100%,calc(var(--n)*0.26)_100%,calc(var(--n)*0.13)_calc(100%_-_var(--n)*0.07),calc(var(--n)*0.13)_calc(100%_-_var(--n)*0.22),calc(var(--n)*0.86)_calc(50%_+_var(--n)*0.25),calc(var(--n)*0.92)_50%,calc(var(--n)*0.86)_calc(50%_-_var(--n)*0.25),calc(var(--n)*0.13)_calc(var(--n)*0.22),calc(var(--n)*0.13)_calc(var(--n)*0.07))] rtl:-scale-x-100", "bg-background after:bg-input/40 group-data-[state=completed]/step:after:bg-success/20 inset-y-0 -start-(--notch) end-0 overflow-hidden group-first/step:rounded-l-(--frame-panel-radius) group-last/step:rounded-r-(--frame-panel-radius) after:absolute after:inset-0 group-data-[state=active]/step:after:bg-blue-500") />
                            <StepperIndicator class="size-3.5 bg-transparent text-current data-[state=active]:bg-transparent data-[state=active]:text-current data-[state=completed]:bg-transparent data-[state=completed]:text-current" />
                            <StepperTitle class="whitespace-nowrap @max-4xl:not-data-[state=active]:sr-only @max-sm:sr-only">
                                "Intake"
                            </StepperTitle>
                            {move || (1 < current.get()).then(|| view! {
                                    <span class="sr-only">", completed"</span>
                            })}
                        </StepperTrigger>
                    </StepperItem>
                    <StepperItem step=2 loading=true class="not-last:flex-none">
                        <StepperTrigger class="data-[state=completed]:text-success-foreground dark:data-[state=completed]:text-success relative isolate h-7 gap-1.5 ps-1.5 pe-4 [--arrow:--spacing(2)] [--notch:--spacing(2)] group-first/step:ps-2 group-first/step:[--notch:0px] group-last/step:pe-2.5 group-last/step:[--arrow:0px] focus-visible:ring-0 data-[state=active]:text-white">
                            <span aria-hidden="true" class=cn!("absolute -z-10 [--a:calc(var(--arrow)*var(--stretch,1))] [--n:calc(var(--notch)*var(--stretch,1))] [clip-path:polygon(calc(var(--n)*0.26)_0,calc(100%_-_var(--a)*1.29)_0,calc(100%_-_var(--a)*1.04)_calc(var(--a)*0.07),calc(100%_-_var(--a)*0.86)_calc(var(--a)*0.25),calc(100%_-_var(--a)*0.14)_calc(50%_-_var(--a)*0.25),calc(100%_-_var(--a)*0.08)_50%,calc(100%_-_var(--a)*0.14)_calc(50%_+_var(--a)*0.25),calc(100%_-_var(--a)*0.86)_calc(100%_-_var(--a)*0.25),calc(100%_-_var(--a)*1.04)_calc(100%_-_var(--a)*0.07),calc(100%_-_var(--a)*1.29)_100%,calc(var(--n)*0.26)_100%,calc(var(--n)*0.13)_calc(100%_-_var(--n)*0.07),calc(var(--n)*0.13)_calc(100%_-_var(--n)*0.22),calc(var(--n)*0.86)_calc(50%_+_var(--n)*0.25),calc(var(--n)*0.92)_50%,calc(var(--n)*0.86)_calc(50%_-_var(--n)*0.25),calc(var(--n)*0.13)_calc(var(--n)*0.22),calc(var(--n)*0.13)_calc(var(--n)*0.07))] rtl:-scale-x-100", "bg-ring/50 -inset-y-0.5 -start-[calc(var(--notch)*var(--stretch)+--spacing(0.5))] -end-0.5 hidden [--stretch:8/7] group-first/step:rounded-l-[calc(var(--frame-panel-radius)+--spacing(0.5))] group-last/step:rounded-r-[calc(var(--frame-panel-radius)+--spacing(0.5))] in-focus-visible:block") />
                            <span aria-hidden="true" class=cn!("absolute -z-10 [--a:calc(var(--arrow)*var(--stretch,1))] [--n:calc(var(--notch)*var(--stretch,1))] [clip-path:polygon(calc(var(--n)*0.26)_0,calc(100%_-_var(--a)*1.29)_0,calc(100%_-_var(--a)*1.04)_calc(var(--a)*0.07),calc(100%_-_var(--a)*0.86)_calc(var(--a)*0.25),calc(100%_-_var(--a)*0.14)_calc(50%_-_var(--a)*0.25),calc(100%_-_var(--a)*0.08)_50%,calc(100%_-_var(--a)*0.14)_calc(50%_+_var(--a)*0.25),calc(100%_-_var(--a)*0.86)_calc(100%_-_var(--a)*0.25),calc(100%_-_var(--a)*1.04)_calc(100%_-_var(--a)*0.07),calc(100%_-_var(--a)*1.29)_100%,calc(var(--n)*0.26)_100%,calc(var(--n)*0.13)_calc(100%_-_var(--n)*0.07),calc(var(--n)*0.13)_calc(100%_-_var(--n)*0.22),calc(var(--n)*0.86)_calc(50%_+_var(--n)*0.25),calc(var(--n)*0.92)_50%,calc(var(--n)*0.86)_calc(50%_-_var(--n)*0.25),calc(var(--n)*0.13)_calc(var(--n)*0.22),calc(var(--n)*0.13)_calc(var(--n)*0.07))] rtl:-scale-x-100", "bg-background after:bg-input/40 group-data-[state=completed]/step:after:bg-success/20 inset-y-0 -start-(--notch) end-0 overflow-hidden group-first/step:rounded-l-(--frame-panel-radius) group-last/step:rounded-r-(--frame-panel-radius) after:absolute after:inset-0 group-data-[state=active]/step:after:bg-blue-500") />
                            <StepperIndicator class="size-3.5 bg-transparent text-current data-[state=active]:bg-transparent data-[state=active]:text-current data-[state=completed]:bg-transparent data-[state=completed]:text-current" />
                            <StepperTitle class="whitespace-nowrap @max-4xl:not-data-[state=active]:sr-only @max-sm:sr-only">
                                "Structure"
                            </StepperTitle>
                            {move || (2 < current.get()).then(|| view! {
                                    <span class="sr-only">", completed"</span>
                            })}
                        </StepperTrigger>
                    </StepperItem>
                    <StepperItem step=3 loading=true class="not-last:flex-none">
                        <StepperTrigger class="data-[state=completed]:text-success-foreground dark:data-[state=completed]:text-success relative isolate h-7 gap-1.5 ps-1.5 pe-4 [--arrow:--spacing(2)] [--notch:--spacing(2)] group-first/step:ps-2 group-first/step:[--notch:0px] group-last/step:pe-2.5 group-last/step:[--arrow:0px] focus-visible:ring-0 data-[state=active]:text-white">
                            <span aria-hidden="true" class=cn!("absolute -z-10 [--a:calc(var(--arrow)*var(--stretch,1))] [--n:calc(var(--notch)*var(--stretch,1))] [clip-path:polygon(calc(var(--n)*0.26)_0,calc(100%_-_var(--a)*1.29)_0,calc(100%_-_var(--a)*1.04)_calc(var(--a)*0.07),calc(100%_-_var(--a)*0.86)_calc(var(--a)*0.25),calc(100%_-_var(--a)*0.14)_calc(50%_-_var(--a)*0.25),calc(100%_-_var(--a)*0.08)_50%,calc(100%_-_var(--a)*0.14)_calc(50%_+_var(--a)*0.25),calc(100%_-_var(--a)*0.86)_calc(100%_-_var(--a)*0.25),calc(100%_-_var(--a)*1.04)_calc(100%_-_var(--a)*0.07),calc(100%_-_var(--a)*1.29)_100%,calc(var(--n)*0.26)_100%,calc(var(--n)*0.13)_calc(100%_-_var(--n)*0.07),calc(var(--n)*0.13)_calc(100%_-_var(--n)*0.22),calc(var(--n)*0.86)_calc(50%_+_var(--n)*0.25),calc(var(--n)*0.92)_50%,calc(var(--n)*0.86)_calc(50%_-_var(--n)*0.25),calc(var(--n)*0.13)_calc(var(--n)*0.22),calc(var(--n)*0.13)_calc(var(--n)*0.07))] rtl:-scale-x-100", "bg-ring/50 -inset-y-0.5 -start-[calc(var(--notch)*var(--stretch)+--spacing(0.5))] -end-0.5 hidden [--stretch:8/7] group-first/step:rounded-l-[calc(var(--frame-panel-radius)+--spacing(0.5))] group-last/step:rounded-r-[calc(var(--frame-panel-radius)+--spacing(0.5))] in-focus-visible:block") />
                            <span aria-hidden="true" class=cn!("absolute -z-10 [--a:calc(var(--arrow)*var(--stretch,1))] [--n:calc(var(--notch)*var(--stretch,1))] [clip-path:polygon(calc(var(--n)*0.26)_0,calc(100%_-_var(--a)*1.29)_0,calc(100%_-_var(--a)*1.04)_calc(var(--a)*0.07),calc(100%_-_var(--a)*0.86)_calc(var(--a)*0.25),calc(100%_-_var(--a)*0.14)_calc(50%_-_var(--a)*0.25),calc(100%_-_var(--a)*0.08)_50%,calc(100%_-_var(--a)*0.14)_calc(50%_+_var(--a)*0.25),calc(100%_-_var(--a)*0.86)_calc(100%_-_var(--a)*0.25),calc(100%_-_var(--a)*1.04)_calc(100%_-_var(--a)*0.07),calc(100%_-_var(--a)*1.29)_100%,calc(var(--n)*0.26)_100%,calc(var(--n)*0.13)_calc(100%_-_var(--n)*0.07),calc(var(--n)*0.13)_calc(100%_-_var(--n)*0.22),calc(var(--n)*0.86)_calc(50%_+_var(--n)*0.25),calc(var(--n)*0.92)_50%,calc(var(--n)*0.86)_calc(50%_-_var(--n)*0.25),calc(var(--n)*0.13)_calc(var(--n)*0.22),calc(var(--n)*0.13)_calc(var(--n)*0.07))] rtl:-scale-x-100", "bg-background after:bg-input/40 group-data-[state=completed]/step:after:bg-success/20 inset-y-0 -start-(--notch) end-0 overflow-hidden group-first/step:rounded-l-(--frame-panel-radius) group-last/step:rounded-r-(--frame-panel-radius) after:absolute after:inset-0 group-data-[state=active]/step:after:bg-blue-500") />
                            <StepperIndicator class="size-3.5 bg-transparent text-current data-[state=active]:bg-transparent data-[state=active]:text-current data-[state=completed]:bg-transparent data-[state=completed]:text-current" />
                            <StepperTitle class="whitespace-nowrap @max-4xl:not-data-[state=active]:sr-only @max-sm:sr-only">
                                "Kick-off"
                            </StepperTitle>
                            {move || (3 < current.get()).then(|| view! {
                                    <span class="sr-only">", completed"</span>
                            })}
                        </StepperTrigger>
                    </StepperItem>
                    <StepperItem step=4 loading=true class="not-last:flex-none">
                        <StepperTrigger class="data-[state=completed]:text-success-foreground dark:data-[state=completed]:text-success relative isolate h-7 gap-1.5 ps-1.5 pe-4 [--arrow:--spacing(2)] [--notch:--spacing(2)] group-first/step:ps-2 group-first/step:[--notch:0px] group-last/step:pe-2.5 group-last/step:[--arrow:0px] focus-visible:ring-0 data-[state=active]:text-white">
                            <span aria-hidden="true" class=cn!("absolute -z-10 [--a:calc(var(--arrow)*var(--stretch,1))] [--n:calc(var(--notch)*var(--stretch,1))] [clip-path:polygon(calc(var(--n)*0.26)_0,calc(100%_-_var(--a)*1.29)_0,calc(100%_-_var(--a)*1.04)_calc(var(--a)*0.07),calc(100%_-_var(--a)*0.86)_calc(var(--a)*0.25),calc(100%_-_var(--a)*0.14)_calc(50%_-_var(--a)*0.25),calc(100%_-_var(--a)*0.08)_50%,calc(100%_-_var(--a)*0.14)_calc(50%_+_var(--a)*0.25),calc(100%_-_var(--a)*0.86)_calc(100%_-_var(--a)*0.25),calc(100%_-_var(--a)*1.04)_calc(100%_-_var(--a)*0.07),calc(100%_-_var(--a)*1.29)_100%,calc(var(--n)*0.26)_100%,calc(var(--n)*0.13)_calc(100%_-_var(--n)*0.07),calc(var(--n)*0.13)_calc(100%_-_var(--n)*0.22),calc(var(--n)*0.86)_calc(50%_+_var(--n)*0.25),calc(var(--n)*0.92)_50%,calc(var(--n)*0.86)_calc(50%_-_var(--n)*0.25),calc(var(--n)*0.13)_calc(var(--n)*0.22),calc(var(--n)*0.13)_calc(var(--n)*0.07))] rtl:-scale-x-100", "bg-ring/50 -inset-y-0.5 -start-[calc(var(--notch)*var(--stretch)+--spacing(0.5))] -end-0.5 hidden [--stretch:8/7] group-first/step:rounded-l-[calc(var(--frame-panel-radius)+--spacing(0.5))] group-last/step:rounded-r-[calc(var(--frame-panel-radius)+--spacing(0.5))] in-focus-visible:block") />
                            <span aria-hidden="true" class=cn!("absolute -z-10 [--a:calc(var(--arrow)*var(--stretch,1))] [--n:calc(var(--notch)*var(--stretch,1))] [clip-path:polygon(calc(var(--n)*0.26)_0,calc(100%_-_var(--a)*1.29)_0,calc(100%_-_var(--a)*1.04)_calc(var(--a)*0.07),calc(100%_-_var(--a)*0.86)_calc(var(--a)*0.25),calc(100%_-_var(--a)*0.14)_calc(50%_-_var(--a)*0.25),calc(100%_-_var(--a)*0.08)_50%,calc(100%_-_var(--a)*0.14)_calc(50%_+_var(--a)*0.25),calc(100%_-_var(--a)*0.86)_calc(100%_-_var(--a)*0.25),calc(100%_-_var(--a)*1.04)_calc(100%_-_var(--a)*0.07),calc(100%_-_var(--a)*1.29)_100%,calc(var(--n)*0.26)_100%,calc(var(--n)*0.13)_calc(100%_-_var(--n)*0.07),calc(var(--n)*0.13)_calc(100%_-_var(--n)*0.22),calc(var(--n)*0.86)_calc(50%_+_var(--n)*0.25),calc(var(--n)*0.92)_50%,calc(var(--n)*0.86)_calc(50%_-_var(--n)*0.25),calc(var(--n)*0.13)_calc(var(--n)*0.22),calc(var(--n)*0.13)_calc(var(--n)*0.07))] rtl:-scale-x-100", "bg-background after:bg-input/40 group-data-[state=completed]/step:after:bg-success/20 inset-y-0 -start-(--notch) end-0 overflow-hidden group-first/step:rounded-l-(--frame-panel-radius) group-last/step:rounded-r-(--frame-panel-radius) after:absolute after:inset-0 group-data-[state=active]/step:after:bg-blue-500") />
                            <StepperIndicator class="size-3.5 bg-transparent text-current data-[state=active]:bg-transparent data-[state=active]:text-current data-[state=completed]:bg-transparent data-[state=completed]:text-current" />
                            <StepperTitle class="whitespace-nowrap @max-4xl:not-data-[state=active]:sr-only @max-sm:sr-only">
                                "Draft"
                            </StepperTitle>
                            {move || (4 < current.get()).then(|| view! {
                                    <span class="sr-only">", completed"</span>
                            })}
                        </StepperTrigger>
                    </StepperItem>
                    <StepperItem step=5 loading=true class="not-last:flex-none">
                        <StepperTrigger class="data-[state=completed]:text-success-foreground dark:data-[state=completed]:text-success relative isolate h-7 gap-1.5 ps-1.5 pe-4 [--arrow:--spacing(2)] [--notch:--spacing(2)] group-first/step:ps-2 group-first/step:[--notch:0px] group-last/step:pe-2.5 group-last/step:[--arrow:0px] focus-visible:ring-0 data-[state=active]:text-white">
                            <span aria-hidden="true" class=cn!("absolute -z-10 [--a:calc(var(--arrow)*var(--stretch,1))] [--n:calc(var(--notch)*var(--stretch,1))] [clip-path:polygon(calc(var(--n)*0.26)_0,calc(100%_-_var(--a)*1.29)_0,calc(100%_-_var(--a)*1.04)_calc(var(--a)*0.07),calc(100%_-_var(--a)*0.86)_calc(var(--a)*0.25),calc(100%_-_var(--a)*0.14)_calc(50%_-_var(--a)*0.25),calc(100%_-_var(--a)*0.08)_50%,calc(100%_-_var(--a)*0.14)_calc(50%_+_var(--a)*0.25),calc(100%_-_var(--a)*0.86)_calc(100%_-_var(--a)*0.25),calc(100%_-_var(--a)*1.04)_calc(100%_-_var(--a)*0.07),calc(100%_-_var(--a)*1.29)_100%,calc(var(--n)*0.26)_100%,calc(var(--n)*0.13)_calc(100%_-_var(--n)*0.07),calc(var(--n)*0.13)_calc(100%_-_var(--n)*0.22),calc(var(--n)*0.86)_calc(50%_+_var(--n)*0.25),calc(var(--n)*0.92)_50%,calc(var(--n)*0.86)_calc(50%_-_var(--n)*0.25),calc(var(--n)*0.13)_calc(var(--n)*0.22),calc(var(--n)*0.13)_calc(var(--n)*0.07))] rtl:-scale-x-100", "bg-ring/50 -inset-y-0.5 -start-[calc(var(--notch)*var(--stretch)+--spacing(0.5))] -end-0.5 hidden [--stretch:8/7] group-first/step:rounded-l-[calc(var(--frame-panel-radius)+--spacing(0.5))] group-last/step:rounded-r-[calc(var(--frame-panel-radius)+--spacing(0.5))] in-focus-visible:block") />
                            <span aria-hidden="true" class=cn!("absolute -z-10 [--a:calc(var(--arrow)*var(--stretch,1))] [--n:calc(var(--notch)*var(--stretch,1))] [clip-path:polygon(calc(var(--n)*0.26)_0,calc(100%_-_var(--a)*1.29)_0,calc(100%_-_var(--a)*1.04)_calc(var(--a)*0.07),calc(100%_-_var(--a)*0.86)_calc(var(--a)*0.25),calc(100%_-_var(--a)*0.14)_calc(50%_-_var(--a)*0.25),calc(100%_-_var(--a)*0.08)_50%,calc(100%_-_var(--a)*0.14)_calc(50%_+_var(--a)*0.25),calc(100%_-_var(--a)*0.86)_calc(100%_-_var(--a)*0.25),calc(100%_-_var(--a)*1.04)_calc(100%_-_var(--a)*0.07),calc(100%_-_var(--a)*1.29)_100%,calc(var(--n)*0.26)_100%,calc(var(--n)*0.13)_calc(100%_-_var(--n)*0.07),calc(var(--n)*0.13)_calc(100%_-_var(--n)*0.22),calc(var(--n)*0.86)_calc(50%_+_var(--n)*0.25),calc(var(--n)*0.92)_50%,calc(var(--n)*0.86)_calc(50%_-_var(--n)*0.25),calc(var(--n)*0.13)_calc(var(--n)*0.22),calc(var(--n)*0.13)_calc(var(--n)*0.07))] rtl:-scale-x-100", "bg-background after:bg-input/40 group-data-[state=completed]/step:after:bg-success/20 inset-y-0 -start-(--notch) end-0 overflow-hidden group-first/step:rounded-l-(--frame-panel-radius) group-last/step:rounded-r-(--frame-panel-radius) after:absolute after:inset-0 group-data-[state=active]/step:after:bg-blue-500") />
                            <StepperIndicator class="size-3.5 bg-transparent text-current data-[state=active]:bg-transparent data-[state=active]:text-current data-[state=completed]:bg-transparent data-[state=completed]:text-current" />
                            <StepperTitle class="whitespace-nowrap @max-4xl:not-data-[state=active]:sr-only @max-sm:sr-only">
                                "Consolidate"
                            </StepperTitle>
                            {move || (5 < current.get()).then(|| view! {
                                    <span class="sr-only">", completed"</span>
                            })}
                        </StepperTrigger>
                    </StepperItem>
                    <StepperItem step=6 loading=true class="not-last:flex-none">
                        <StepperTrigger class="data-[state=completed]:text-success-foreground dark:data-[state=completed]:text-success relative isolate h-7 gap-1.5 ps-1.5 pe-4 [--arrow:--spacing(2)] [--notch:--spacing(2)] group-first/step:ps-2 group-first/step:[--notch:0px] group-last/step:pe-2.5 group-last/step:[--arrow:0px] focus-visible:ring-0 data-[state=active]:text-white">
                            <span aria-hidden="true" class=cn!("absolute -z-10 [--a:calc(var(--arrow)*var(--stretch,1))] [--n:calc(var(--notch)*var(--stretch,1))] [clip-path:polygon(calc(var(--n)*0.26)_0,calc(100%_-_var(--a)*1.29)_0,calc(100%_-_var(--a)*1.04)_calc(var(--a)*0.07),calc(100%_-_var(--a)*0.86)_calc(var(--a)*0.25),calc(100%_-_var(--a)*0.14)_calc(50%_-_var(--a)*0.25),calc(100%_-_var(--a)*0.08)_50%,calc(100%_-_var(--a)*0.14)_calc(50%_+_var(--a)*0.25),calc(100%_-_var(--a)*0.86)_calc(100%_-_var(--a)*0.25),calc(100%_-_var(--a)*1.04)_calc(100%_-_var(--a)*0.07),calc(100%_-_var(--a)*1.29)_100%,calc(var(--n)*0.26)_100%,calc(var(--n)*0.13)_calc(100%_-_var(--n)*0.07),calc(var(--n)*0.13)_calc(100%_-_var(--n)*0.22),calc(var(--n)*0.86)_calc(50%_+_var(--n)*0.25),calc(var(--n)*0.92)_50%,calc(var(--n)*0.86)_calc(50%_-_var(--n)*0.25),calc(var(--n)*0.13)_calc(var(--n)*0.22),calc(var(--n)*0.13)_calc(var(--n)*0.07))] rtl:-scale-x-100", "bg-ring/50 -inset-y-0.5 -start-[calc(var(--notch)*var(--stretch)+--spacing(0.5))] -end-0.5 hidden [--stretch:8/7] group-first/step:rounded-l-[calc(var(--frame-panel-radius)+--spacing(0.5))] group-last/step:rounded-r-[calc(var(--frame-panel-radius)+--spacing(0.5))] in-focus-visible:block") />
                            <span aria-hidden="true" class=cn!("absolute -z-10 [--a:calc(var(--arrow)*var(--stretch,1))] [--n:calc(var(--notch)*var(--stretch,1))] [clip-path:polygon(calc(var(--n)*0.26)_0,calc(100%_-_var(--a)*1.29)_0,calc(100%_-_var(--a)*1.04)_calc(var(--a)*0.07),calc(100%_-_var(--a)*0.86)_calc(var(--a)*0.25),calc(100%_-_var(--a)*0.14)_calc(50%_-_var(--a)*0.25),calc(100%_-_var(--a)*0.08)_50%,calc(100%_-_var(--a)*0.14)_calc(50%_+_var(--a)*0.25),calc(100%_-_var(--a)*0.86)_calc(100%_-_var(--a)*0.25),calc(100%_-_var(--a)*1.04)_calc(100%_-_var(--a)*0.07),calc(100%_-_var(--a)*1.29)_100%,calc(var(--n)*0.26)_100%,calc(var(--n)*0.13)_calc(100%_-_var(--n)*0.07),calc(var(--n)*0.13)_calc(100%_-_var(--n)*0.22),calc(var(--n)*0.86)_calc(50%_+_var(--n)*0.25),calc(var(--n)*0.92)_50%,calc(var(--n)*0.86)_calc(50%_-_var(--n)*0.25),calc(var(--n)*0.13)_calc(var(--n)*0.22),calc(var(--n)*0.13)_calc(var(--n)*0.07))] rtl:-scale-x-100", "bg-background after:bg-input/40 group-data-[state=completed]/step:after:bg-success/20 inset-y-0 -start-(--notch) end-0 overflow-hidden group-first/step:rounded-l-(--frame-panel-radius) group-last/step:rounded-r-(--frame-panel-radius) after:absolute after:inset-0 group-data-[state=active]/step:after:bg-blue-500") />
                            <StepperIndicator class="size-3.5 bg-transparent text-current data-[state=active]:bg-transparent data-[state=active]:text-current data-[state=completed]:bg-transparent data-[state=completed]:text-current" />
                            <StepperTitle class="whitespace-nowrap @max-4xl:not-data-[state=active]:sr-only @max-sm:sr-only">
                                "Internal check"
                            </StepperTitle>
                            {move || (6 < current.get()).then(|| view! {
                                    <span class="sr-only">", completed"</span>
                            })}
                        </StepperTrigger>
                    </StepperItem>
                    <StepperItem step=7 loading=true class="not-last:flex-none">
                        <StepperTrigger class="data-[state=completed]:text-success-foreground dark:data-[state=completed]:text-success relative isolate h-7 gap-1.5 ps-1.5 pe-4 [--arrow:--spacing(2)] [--notch:--spacing(2)] group-first/step:ps-2 group-first/step:[--notch:0px] group-last/step:pe-2.5 group-last/step:[--arrow:0px] focus-visible:ring-0 data-[state=active]:text-white">
                            <span aria-hidden="true" class=cn!("absolute -z-10 [--a:calc(var(--arrow)*var(--stretch,1))] [--n:calc(var(--notch)*var(--stretch,1))] [clip-path:polygon(calc(var(--n)*0.26)_0,calc(100%_-_var(--a)*1.29)_0,calc(100%_-_var(--a)*1.04)_calc(var(--a)*0.07),calc(100%_-_var(--a)*0.86)_calc(var(--a)*0.25),calc(100%_-_var(--a)*0.14)_calc(50%_-_var(--a)*0.25),calc(100%_-_var(--a)*0.08)_50%,calc(100%_-_var(--a)*0.14)_calc(50%_+_var(--a)*0.25),calc(100%_-_var(--a)*0.86)_calc(100%_-_var(--a)*0.25),calc(100%_-_var(--a)*1.04)_calc(100%_-_var(--a)*0.07),calc(100%_-_var(--a)*1.29)_100%,calc(var(--n)*0.26)_100%,calc(var(--n)*0.13)_calc(100%_-_var(--n)*0.07),calc(var(--n)*0.13)_calc(100%_-_var(--n)*0.22),calc(var(--n)*0.86)_calc(50%_+_var(--n)*0.25),calc(var(--n)*0.92)_50%,calc(var(--n)*0.86)_calc(50%_-_var(--n)*0.25),calc(var(--n)*0.13)_calc(var(--n)*0.22),calc(var(--n)*0.13)_calc(var(--n)*0.07))] rtl:-scale-x-100", "bg-ring/50 -inset-y-0.5 -start-[calc(var(--notch)*var(--stretch)+--spacing(0.5))] -end-0.5 hidden [--stretch:8/7] group-first/step:rounded-l-[calc(var(--frame-panel-radius)+--spacing(0.5))] group-last/step:rounded-r-[calc(var(--frame-panel-radius)+--spacing(0.5))] in-focus-visible:block") />
                            <span aria-hidden="true" class=cn!("absolute -z-10 [--a:calc(var(--arrow)*var(--stretch,1))] [--n:calc(var(--notch)*var(--stretch,1))] [clip-path:polygon(calc(var(--n)*0.26)_0,calc(100%_-_var(--a)*1.29)_0,calc(100%_-_var(--a)*1.04)_calc(var(--a)*0.07),calc(100%_-_var(--a)*0.86)_calc(var(--a)*0.25),calc(100%_-_var(--a)*0.14)_calc(50%_-_var(--a)*0.25),calc(100%_-_var(--a)*0.08)_50%,calc(100%_-_var(--a)*0.14)_calc(50%_+_var(--a)*0.25),calc(100%_-_var(--a)*0.86)_calc(100%_-_var(--a)*0.25),calc(100%_-_var(--a)*1.04)_calc(100%_-_var(--a)*0.07),calc(100%_-_var(--a)*1.29)_100%,calc(var(--n)*0.26)_100%,calc(var(--n)*0.13)_calc(100%_-_var(--n)*0.07),calc(var(--n)*0.13)_calc(100%_-_var(--n)*0.22),calc(var(--n)*0.86)_calc(50%_+_var(--n)*0.25),calc(var(--n)*0.92)_50%,calc(var(--n)*0.86)_calc(50%_-_var(--n)*0.25),calc(var(--n)*0.13)_calc(var(--n)*0.22),calc(var(--n)*0.13)_calc(var(--n)*0.07))] rtl:-scale-x-100", "bg-background after:bg-input/40 group-data-[state=completed]/step:after:bg-success/20 inset-y-0 -start-(--notch) end-0 overflow-hidden group-first/step:rounded-l-(--frame-panel-radius) group-last/step:rounded-r-(--frame-panel-radius) after:absolute after:inset-0 group-data-[state=active]/step:after:bg-blue-500") />
                            <StepperIndicator class="size-3.5 bg-transparent text-current data-[state=active]:bg-transparent data-[state=active]:text-current data-[state=completed]:bg-transparent data-[state=completed]:text-current" />
                            <StepperTitle class="whitespace-nowrap @max-4xl:not-data-[state=active]:sr-only @max-sm:sr-only">
                                "Negotiate"
                            </StepperTitle>
                            {move || (7 < current.get()).then(|| view! {
                                    <span class="sr-only">", completed"</span>
                            })}
                        </StepperTrigger>
                    </StepperItem>
                    <StepperItem step=8 loading=true class="not-last:flex-none">
                        <StepperTrigger tabindex=Signal::derive(move || if current.get() > 8 { Some(0) } else { None }) class="data-[state=completed]:text-success-foreground dark:data-[state=completed]:text-success relative isolate h-7 gap-1.5 ps-1.5 pe-4 [--arrow:--spacing(2)] [--notch:--spacing(2)] group-first/step:ps-2 group-first/step:[--notch:0px] group-last/step:pe-2.5 group-last/step:[--arrow:0px] focus-visible:ring-0 data-[state=active]:text-white">
                            <span aria-hidden="true" class=cn!("absolute -z-10 [--a:calc(var(--arrow)*var(--stretch,1))] [--n:calc(var(--notch)*var(--stretch,1))] [clip-path:polygon(calc(var(--n)*0.26)_0,calc(100%_-_var(--a)*1.29)_0,calc(100%_-_var(--a)*1.04)_calc(var(--a)*0.07),calc(100%_-_var(--a)*0.86)_calc(var(--a)*0.25),calc(100%_-_var(--a)*0.14)_calc(50%_-_var(--a)*0.25),calc(100%_-_var(--a)*0.08)_50%,calc(100%_-_var(--a)*0.14)_calc(50%_+_var(--a)*0.25),calc(100%_-_var(--a)*0.86)_calc(100%_-_var(--a)*0.25),calc(100%_-_var(--a)*1.04)_calc(100%_-_var(--a)*0.07),calc(100%_-_var(--a)*1.29)_100%,calc(var(--n)*0.26)_100%,calc(var(--n)*0.13)_calc(100%_-_var(--n)*0.07),calc(var(--n)*0.13)_calc(100%_-_var(--n)*0.22),calc(var(--n)*0.86)_calc(50%_+_var(--n)*0.25),calc(var(--n)*0.92)_50%,calc(var(--n)*0.86)_calc(50%_-_var(--n)*0.25),calc(var(--n)*0.13)_calc(var(--n)*0.22),calc(var(--n)*0.13)_calc(var(--n)*0.07))] rtl:-scale-x-100", "bg-ring/50 -inset-y-0.5 -start-[calc(var(--notch)*var(--stretch)+--spacing(0.5))] -end-0.5 hidden [--stretch:8/7] group-first/step:rounded-l-[calc(var(--frame-panel-radius)+--spacing(0.5))] group-last/step:rounded-r-[calc(var(--frame-panel-radius)+--spacing(0.5))] in-focus-visible:block") />
                            <span aria-hidden="true" class=cn!("absolute -z-10 [--a:calc(var(--arrow)*var(--stretch,1))] [--n:calc(var(--notch)*var(--stretch,1))] [clip-path:polygon(calc(var(--n)*0.26)_0,calc(100%_-_var(--a)*1.29)_0,calc(100%_-_var(--a)*1.04)_calc(var(--a)*0.07),calc(100%_-_var(--a)*0.86)_calc(var(--a)*0.25),calc(100%_-_var(--a)*0.14)_calc(50%_-_var(--a)*0.25),calc(100%_-_var(--a)*0.08)_50%,calc(100%_-_var(--a)*0.14)_calc(50%_+_var(--a)*0.25),calc(100%_-_var(--a)*0.86)_calc(100%_-_var(--a)*0.25),calc(100%_-_var(--a)*1.04)_calc(100%_-_var(--a)*0.07),calc(100%_-_var(--a)*1.29)_100%,calc(var(--n)*0.26)_100%,calc(var(--n)*0.13)_calc(100%_-_var(--n)*0.07),calc(var(--n)*0.13)_calc(100%_-_var(--n)*0.22),calc(var(--n)*0.86)_calc(50%_+_var(--n)*0.25),calc(var(--n)*0.92)_50%,calc(var(--n)*0.86)_calc(50%_-_var(--n)*0.25),calc(var(--n)*0.13)_calc(var(--n)*0.22),calc(var(--n)*0.13)_calc(var(--n)*0.07))] rtl:-scale-x-100", "bg-background after:bg-input/40 group-data-[state=completed]/step:after:bg-success/20 inset-y-0 -start-(--notch) end-0 overflow-hidden group-first/step:rounded-l-(--frame-panel-radius) group-last/step:rounded-r-(--frame-panel-radius) after:absolute after:inset-0 group-data-[state=active]/step:after:bg-blue-500") />
                            <StepperIndicator class="size-3.5 bg-transparent text-current data-[state=active]:bg-transparent data-[state=active]:text-current data-[state=completed]:bg-transparent data-[state=completed]:text-current" />
                            <StepperTitle class="whitespace-nowrap @max-4xl:not-data-[state=active]:sr-only @max-sm:sr-only">
                                "Package"
                            </StepperTitle>
                            {move || (8 < current.get()).then(|| view! {
                                    <span class="sr-only">", completed"</span>
                            })}
                        </StepperTrigger>
                    </StepperItem>
                </StepperNav>
            </Frame>
            <StepperPanel class="text-center">
                <StepperContent value=1>
                    <p class="text-muted-foreground text-xs">
                        "Step "
                        {"1"}
                        {" of "}
                        {"8"}
                    </p>
                    <p class="text-sm font-medium">"Intake"</p>
                    <p class="text-muted-foreground text-sm">"Log the brief, scope and deadline."</p>
                </StepperContent>
                <StepperContent value=2>
                    <p class="text-muted-foreground text-xs">
                        "Step "
                        {"2"}
                        {" of "}
                        {"8"}
                    </p>
                    <p class="text-sm font-medium">"Structure"</p>
                    <p class="text-muted-foreground text-sm">"Outline the sections and name owners."</p>
                </StepperContent>
                <StepperContent value=3>
                    <p class="text-muted-foreground text-xs">
                        "Step "
                        {"3"}
                        {" of "}
                        {"8"}
                    </p>
                    <p class="text-sm font-medium">"Kick-off"</p>
                    <p class="text-muted-foreground text-sm">"Brief writers on tone and timeline."</p>
                </StepperContent>
                <StepperContent value=4>
                    <p class="text-muted-foreground text-xs">
                        "Step "
                        {"4"}
                        {" of "}
                        {"8"}
                    </p>
                    <p class="text-sm font-medium">"Draft"</p>
                    <p class="text-muted-foreground text-sm">"Write a first pass of every section."</p>
                </StepperContent>
                <StepperContent value=5>
                    <p class="text-muted-foreground text-xs">
                        "Step "
                        {"5"}
                        {" of "}
                        {"8"}
                    </p>
                    <p class="text-sm font-medium">"Consolidate"</p>
                    <p class="text-muted-foreground text-sm">"Merge sections into one voice."</p>
                </StepperContent>
                <StepperContent value=6>
                    <p class="text-muted-foreground text-xs">
                        "Step "
                        {"6"}
                        {" of "}
                        {"8"}
                    </p>
                    <p class="text-sm font-medium">"Internal check"</p>
                    <p class="text-muted-foreground text-sm">"Legal and finance review terms."</p>
                </StepperContent>
                <StepperContent value=7>
                    <p class="text-muted-foreground text-xs">
                        "Step "
                        {"7"}
                        {" of "}
                        {"8"}
                    </p>
                    <p class="text-sm font-medium">"Negotiate"</p>
                    <p class="text-muted-foreground text-sm">"Settle open terms with procurement."</p>
                </StepperContent>
                <StepperContent value=8>
                    <p class="text-muted-foreground text-xs">
                        "Step "
                        {"8"}
                        {" of "}
                        {"8"}
                    </p>
                    <p class="text-sm font-medium">"Package"</p>
                    <p class="text-muted-foreground text-sm">"Export, sign and send the proposal."</p>
                </StepperContent>
                <StepperContent value=9>
                    <p class="text-muted-foreground text-xs">
                        "All "
                        {"8"}
                        {" steps done"}
                    </p>
                    <p class="text-sm font-medium">"Proposal sent"</p>
                    <p class="text-muted-foreground text-sm">
                        "The packaged proposal is out with the client."
                    </p>
                </StepperContent>
                <div class="mt-3 flex justify-center gap-2">
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm disabled=Signal::derive(move || current.get() == 1) on:click=move |_| {
                            let step = current.get() - 1;
                            current.set(step);
                            if step == 1 { let _ = next_ref.get_untracked().map(|el| el.focus()); }
                            if step > 8 { let _ = prev_ref.get_untracked().map(|el| el.focus()); }
                        } {..} node_ref=prev_ref>
                        "Previous"
                    </Button>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm disabled=Signal::derive(move || current.get() > 8) on:click=move |_| {
                            let step = current.get() + 1;
                            current.set(step);
                            if step == 1 { let _ = next_ref.get_untracked().map(|el| el.focus()); }
                            if step > 8 { let _ = prev_ref.get_untracked().map(|el| el.focus()); }
                        } {..} node_ref=next_ref>
                        "Next"
                    </Button>
                </div>
            </StepperPanel>
        </Stepper>
    }
}
