use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CStepper43() -> impl IntoView {
    let phase = RwSignal::new(3);
    let task = RwSignal::new(3);
    let open = RwSignal::new(true);
    let prev_ref = NodeRef::<leptos::html::Button>::new();
    let next_ref = NodeRef::<leptos::html::Button>::new();
    view! {
        <Stepper value=phase on_value_change=move |next| { if next == phase.get() { open.set(!open.get()); } else {
                    phase.set(next);
                    task.set(1);
                    open.set(true);
            } } orientation=Orientation::Vertical indicators=StepIndicators::default().completed(|| view! {
                <Icon icon=lucide::CHECK_ICON decorative=false stroke_width="2.88" class="size-2.5 *:stroke-[2.88]" attr:aria-hidden="true" />
            }) class="@container mx-auto w-full max-w-lg" attr:aria-label="Ticket resolution">
            <div class="flex flex-col gap-6 @md:flex-row @md:items-start">
                <StepperNav class="w-full max-w-60 shrink-0 gap-2">
                    <StepperItem step=1 class="items-stretch">
                        <Collapsible open=Signal::derive(move || open.get() && phase.get() == 1)>
                            <Frame class=Signal::derive(move || cn!("gap-0 overflow-hidden p-2 transition-colors duration-200", if !(open.get() && phase.get() == 1) { "-m-px border-transparent bg-transparent" } else { "" }))>
                                <StepperTrigger id="c-stepper-43-id-phase-1" controls=Signal::derive(move || if open.get() && phase.get() == 1 { Some("c-stepper-43-id-tasks-1".to_string()) } else { None }) attr:aria-expanded=move || if open.get() { (phase.get() == 1).to_string() } else { "false".to_string() } on:keyup=move |ev| { if ev.key() == " " { ev.prevent_default(); } } class="relative gap-2 text-start after:absolute after:-inset-2">
                                    <StepperIndicator class="border-border bg-muted/50 text-muted-foreground data-[state=active]:border-ring/50 data-[state=active]:text-foreground data-[state=completed]:border-success data-[state=completed]:bg-success/10 data-[state=completed]:text-success size-4.5 border leading-none font-medium data-[state=active]:bg-transparent">
                                        "1"
                                    </StepperIndicator>
                                    <StepperTitle class="data-[state=inactive]:text-muted-foreground min-w-0 flex-1 truncate leading-5">
                                        "Resolution Planning"
                                    </StepperTitle>
                                    {move || (1 < phase.get()).then(|| view! {
                                            <span class="sr-only">", completed"</span>
                                    })}
                                    <Icon icon=lucide::CHEVRON_RIGHT_ICON decorative=false class=Signal::derive(move || cn!("size-3.5 shrink-0 transition-transform", if open.get() && phase.get() == 1 { "text-foreground rotate-90" } else { "text-ring rtl:rotate-180" })) attr:aria-hidden="true" />
                                </StepperTrigger>
                                <CollapsibleContent id="c-stepper-43-id-tasks-1" class="-mx-2 h-(--collapsible-panel-height) overflow-hidden transition-[height] duration-200 ease-out data-ending-style:h-0 data-starting-style:h-0 motion-reduce:transition-none">
                                    <Stepper value=Signal::derive(move || if phase.get() == 1 { task.get() } else if 1 < phase.get() { 4 } else { 0 }) on_value_change=move |next| { if phase.get_untracked() == 1 { task.set(next) } } orientation=Orientation::Vertical indicators=StepIndicators::default().completed(|| view! {
                                            <Icon icon=lucide::CHECK_ICON decorative=false stroke_width="2.88" class="size-2.5 *:stroke-[2.88]" attr:aria-hidden="true" />
                                        }).inactive(|| view! {
                                            <Icon icon=lucide::CIRCLE_DASHED_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                                        }).loading(|| view! {
                                            <svg viewBox="0 0 14 14" fill="none" stroke-width="1.2" class="size-3.5" aria-hidden="true" inner_html={r##"<circle cx="7" cy="7" r="6" pathLength="40" stroke-dasharray="3 1" transform="rotate(-54 7 7)" class="stroke-ring/80" /><circle cx="7" cy="7" r="6" pathLength="360" stroke-dasharray="140 220" stroke-dashoffset="118" class="origin-center stroke-blue-500 motion-safe:animate-spin" />"##} />
                                        }) class="mt-2.5" attr:aria-label="Resolution Planning tasks">
                                        <StepperNav class="w-full">
                                            <StepperItem step=1 loading=true class="items-stretch">
                                                <StepperTrigger id="c-stepper-43-id-task-1-1" controls="c-stepper-43-id-panel" class="data-[state=active]:bg-background relative h-7 gap-2 rounded-none ps-7.5 pe-2 text-start before:absolute before:inset-y-1.25 before:start-0 before:w-0.75 before:rounded-e-full focus-visible:ring-inset data-[state=active]:before:bg-blue-500">
                                                    <StepperIndicator class="text-ring/60 data-[state=completed]:border-success data-[state=completed]:bg-success/10 data-[state=completed]:text-success size-3.5 bg-transparent data-[state=active]:bg-transparent data-[state=completed]:border" />
                                                    <StepperTitle class="data-[state=inactive]:text-muted-foreground min-w-0 flex-1 truncate leading-5">
                                                        "Review Ticket"
                                                    </StepperTitle>
                                                    {move || ((if phase.get() == 1 { 1 < task.get() } else { 1 < phase.get() }) || phase.get() == 1 && task.get() == 1).then(|| view! {
                                                            <span class="sr-only">
                                                                {move || if if phase.get() == 1 { 1 < task.get() } else { 1 < phase.get() } { Some(", completed") } else if phase.get() == 1 && task.get() == 1 { Some(", in progress") } else { None }}
                                                            </span>
                                                    })}
                                                </StepperTrigger>
                                            </StepperItem>
                                            <StepperItem step=2 loading=true class="items-stretch">
                                                <StepperTrigger id="c-stepper-43-id-task-1-2" controls="c-stepper-43-id-panel" class="data-[state=active]:bg-background relative h-7 gap-2 rounded-none ps-7.5 pe-2 text-start before:absolute before:inset-y-1.25 before:start-0 before:w-0.75 before:rounded-e-full focus-visible:ring-inset data-[state=active]:before:bg-blue-500">
                                                    <StepperIndicator class="text-ring/60 data-[state=completed]:border-success data-[state=completed]:bg-success/10 data-[state=completed]:text-success size-3.5 bg-transparent data-[state=active]:bg-transparent data-[state=completed]:border" />
                                                    <StepperTitle class="data-[state=inactive]:text-muted-foreground min-w-0 flex-1 truncate leading-5">
                                                        "Find Root Cause"
                                                    </StepperTitle>
                                                    {move || ((if phase.get() == 1 { 2 < task.get() } else { 1 < phase.get() }) || phase.get() == 1 && task.get() == 2).then(|| view! {
                                                            <span class="sr-only">
                                                                {move || if if phase.get() == 1 { 2 < task.get() } else { 1 < phase.get() } { Some(", completed") } else if phase.get() == 1 && task.get() == 2 { Some(", in progress") } else { None }}
                                                            </span>
                                                    })}
                                                </StepperTrigger>
                                            </StepperItem>
                                            <StepperItem step=3 loading=true class="items-stretch">
                                                <StepperTrigger id="c-stepper-43-id-task-1-3" controls="c-stepper-43-id-panel" class="data-[state=active]:bg-background relative h-7 gap-2 rounded-none ps-7.5 pe-2 text-start before:absolute before:inset-y-1.25 before:start-0 before:w-0.75 before:rounded-e-full focus-visible:ring-inset data-[state=active]:before:bg-blue-500">
                                                    <StepperIndicator class="text-ring/60 data-[state=completed]:border-success data-[state=completed]:bg-success/10 data-[state=completed]:text-success size-3.5 bg-transparent data-[state=active]:bg-transparent data-[state=completed]:border" />
                                                    <StepperTitle class="data-[state=inactive]:text-muted-foreground min-w-0 flex-1 truncate leading-5">
                                                        "Draft Plan"
                                                    </StepperTitle>
                                                    {move || ((if phase.get() == 1 { 3 < task.get() } else { 1 < phase.get() }) || phase.get() == 1 && task.get() == 3).then(|| view! {
                                                            <span class="sr-only">
                                                                {move || if if phase.get() == 1 { 3 < task.get() } else { 1 < phase.get() } { Some(", completed") } else if phase.get() == 1 && task.get() == 3 { Some(", in progress") } else { None }}
                                                            </span>
                                                    })}
                                                </StepperTrigger>
                                            </StepperItem>
                                        </StepperNav>
                                    </Stepper>
                                </CollapsibleContent>
                            </Frame>
                        </Collapsible>
                    </StepperItem>
                    <StepperItem step=2 class="items-stretch">
                        <Collapsible open=Signal::derive(move || open.get() && phase.get() == 2)>
                            <Frame class=Signal::derive(move || cn!("gap-0 overflow-hidden p-2 transition-colors duration-200", if !(open.get() && phase.get() == 2) { "-m-px border-transparent bg-transparent" } else { "" }))>
                                <StepperTrigger id="c-stepper-43-id-phase-2" controls=Signal::derive(move || if open.get() && phase.get() == 2 { Some("c-stepper-43-id-tasks-2".to_string()) } else { None }) attr:aria-expanded=move || if open.get() { (phase.get() == 2).to_string() } else { "false".to_string() } on:keyup=move |ev| { if ev.key() == " " { ev.prevent_default(); } } class="relative gap-2 text-start after:absolute after:-inset-2">
                                    <StepperIndicator class="border-border bg-muted/50 text-muted-foreground data-[state=active]:border-ring/50 data-[state=active]:text-foreground data-[state=completed]:border-success data-[state=completed]:bg-success/10 data-[state=completed]:text-success size-4.5 border leading-none font-medium data-[state=active]:bg-transparent">
                                        "2"
                                    </StepperIndicator>
                                    <StepperTitle class="data-[state=inactive]:text-muted-foreground min-w-0 flex-1 truncate leading-5">
                                        "Scope Alignment"
                                    </StepperTitle>
                                    {move || (2 < phase.get()).then(|| view! {
                                            <span class="sr-only">", completed"</span>
                                    })}
                                    <Icon icon=lucide::CHEVRON_RIGHT_ICON decorative=false class=Signal::derive(move || cn!("size-3.5 shrink-0 transition-transform", if open.get() && phase.get() == 2 { "text-foreground rotate-90" } else { "text-ring rtl:rotate-180" })) attr:aria-hidden="true" />
                                </StepperTrigger>
                                <CollapsibleContent id="c-stepper-43-id-tasks-2" class="-mx-2 h-(--collapsible-panel-height) overflow-hidden transition-[height] duration-200 ease-out data-ending-style:h-0 data-starting-style:h-0 motion-reduce:transition-none">
                                    <Stepper value=Signal::derive(move || if phase.get() == 2 { task.get() } else if 2 < phase.get() { 4 } else { 0 }) on_value_change=move |next| { if phase.get_untracked() == 2 { task.set(next) } } orientation=Orientation::Vertical indicators=StepIndicators::default().completed(|| view! {
                                            <Icon icon=lucide::CHECK_ICON decorative=false stroke_width="2.88" class="size-2.5 *:stroke-[2.88]" attr:aria-hidden="true" />
                                        }).inactive(|| view! {
                                            <Icon icon=lucide::CIRCLE_DASHED_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                                        }).loading(|| view! {
                                            <svg viewBox="0 0 14 14" fill="none" stroke-width="1.2" class="size-3.5" aria-hidden="true" inner_html={r##"<circle cx="7" cy="7" r="6" pathLength="40" stroke-dasharray="3 1" transform="rotate(-54 7 7)" class="stroke-ring/80" /><circle cx="7" cy="7" r="6" pathLength="360" stroke-dasharray="140 220" stroke-dashoffset="118" class="origin-center stroke-blue-500 motion-safe:animate-spin" />"##} />
                                        }) class="mt-2.5" attr:aria-label="Scope Alignment tasks">
                                        <StepperNav class="w-full">
                                            <StepperItem step=1 loading=true class="items-stretch">
                                                <StepperTrigger id="c-stepper-43-id-task-2-1" controls="c-stepper-43-id-panel" class="data-[state=active]:bg-background relative h-7 gap-2 rounded-none ps-7.5 pe-2 text-start before:absolute before:inset-y-1.25 before:start-0 before:w-0.75 before:rounded-e-full focus-visible:ring-inset data-[state=active]:before:bg-blue-500">
                                                    <StepperIndicator class="text-ring/60 data-[state=completed]:border-success data-[state=completed]:bg-success/10 data-[state=completed]:text-success size-3.5 bg-transparent data-[state=active]:bg-transparent data-[state=completed]:border" />
                                                    <StepperTitle class="data-[state=inactive]:text-muted-foreground min-w-0 flex-1 truncate leading-5">
                                                        "Confirm Impact"
                                                    </StepperTitle>
                                                    {move || ((if phase.get() == 2 { 1 < task.get() } else { 2 < phase.get() }) || phase.get() == 2 && task.get() == 1).then(|| view! {
                                                            <span class="sr-only">
                                                                {move || if if phase.get() == 2 { 1 < task.get() } else { 2 < phase.get() } { Some(", completed") } else if phase.get() == 2 && task.get() == 1 { Some(", in progress") } else { None }}
                                                            </span>
                                                    })}
                                                </StepperTrigger>
                                            </StepperItem>
                                            <StepperItem step=2 loading=true class="items-stretch">
                                                <StepperTrigger id="c-stepper-43-id-task-2-2" controls="c-stepper-43-id-panel" class="data-[state=active]:bg-background relative h-7 gap-2 rounded-none ps-7.5 pe-2 text-start before:absolute before:inset-y-1.25 before:start-0 before:w-0.75 before:rounded-e-full focus-visible:ring-inset data-[state=active]:before:bg-blue-500">
                                                    <StepperIndicator class="text-ring/60 data-[state=completed]:border-success data-[state=completed]:bg-success/10 data-[state=completed]:text-success size-3.5 bg-transparent data-[state=active]:bg-transparent data-[state=completed]:border" />
                                                    <StepperTitle class="data-[state=inactive]:text-muted-foreground min-w-0 flex-1 truncate leading-5">
                                                        "Agree on Scope"
                                                    </StepperTitle>
                                                    {move || ((if phase.get() == 2 { 2 < task.get() } else { 2 < phase.get() }) || phase.get() == 2 && task.get() == 2).then(|| view! {
                                                            <span class="sr-only">
                                                                {move || if if phase.get() == 2 { 2 < task.get() } else { 2 < phase.get() } { Some(", completed") } else if phase.get() == 2 && task.get() == 2 { Some(", in progress") } else { None }}
                                                            </span>
                                                    })}
                                                </StepperTrigger>
                                            </StepperItem>
                                            <StepperItem step=3 loading=true class="items-stretch">
                                                <StepperTrigger id="c-stepper-43-id-task-2-3" controls="c-stepper-43-id-panel" class="data-[state=active]:bg-background relative h-7 gap-2 rounded-none ps-7.5 pe-2 text-start before:absolute before:inset-y-1.25 before:start-0 before:w-0.75 before:rounded-e-full focus-visible:ring-inset data-[state=active]:before:bg-blue-500">
                                                    <StepperIndicator class="text-ring/60 data-[state=completed]:border-success data-[state=completed]:bg-success/10 data-[state=completed]:text-success size-3.5 bg-transparent data-[state=active]:bg-transparent data-[state=completed]:border" />
                                                    <StepperTitle class="data-[state=inactive]:text-muted-foreground min-w-0 flex-1 truncate leading-5">
                                                        "Assign Owners"
                                                    </StepperTitle>
                                                    {move || ((if phase.get() == 2 { 3 < task.get() } else { 2 < phase.get() }) || phase.get() == 2 && task.get() == 3).then(|| view! {
                                                            <span class="sr-only">
                                                                {move || if if phase.get() == 2 { 3 < task.get() } else { 2 < phase.get() } { Some(", completed") } else if phase.get() == 2 && task.get() == 3 { Some(", in progress") } else { None }}
                                                            </span>
                                                    })}
                                                </StepperTrigger>
                                            </StepperItem>
                                        </StepperNav>
                                    </Stepper>
                                </CollapsibleContent>
                            </Frame>
                        </Collapsible>
                    </StepperItem>
                    <StepperItem step=3 class="items-stretch">
                        <Collapsible open=Signal::derive(move || open.get() && phase.get() == 3)>
                            <Frame class=Signal::derive(move || cn!("gap-0 overflow-hidden p-2 transition-colors duration-200", if !(open.get() && phase.get() == 3) { "-m-px border-transparent bg-transparent" } else { "" }))>
                                <StepperTrigger id="c-stepper-43-id-phase-3" controls=Signal::derive(move || if open.get() && phase.get() == 3 { Some("c-stepper-43-id-tasks-3".to_string()) } else { None }) attr:aria-expanded=move || if open.get() { (phase.get() == 3).to_string() } else { "false".to_string() } on:keyup=move |ev| { if ev.key() == " " { ev.prevent_default(); } } class="relative gap-2 text-start after:absolute after:-inset-2">
                                    <StepperIndicator class="border-border bg-muted/50 text-muted-foreground data-[state=active]:border-ring/50 data-[state=active]:text-foreground data-[state=completed]:border-success data-[state=completed]:bg-success/10 data-[state=completed]:text-success size-4.5 border leading-none font-medium data-[state=active]:bg-transparent">
                                        "3"
                                    </StepperIndicator>
                                    <StepperTitle class="data-[state=inactive]:text-muted-foreground min-w-0 flex-1 truncate leading-5">
                                        "Implementation"
                                    </StepperTitle>
                                    {move || (3 < phase.get()).then(|| view! {
                                            <span class="sr-only">", completed"</span>
                                    })}
                                    <Icon icon=lucide::CHEVRON_RIGHT_ICON decorative=false class=Signal::derive(move || cn!("size-3.5 shrink-0 transition-transform", if open.get() && phase.get() == 3 { "text-foreground rotate-90" } else { "text-ring rtl:rotate-180" })) attr:aria-hidden="true" />
                                </StepperTrigger>
                                <CollapsibleContent id="c-stepper-43-id-tasks-3" class="-mx-2 h-(--collapsible-panel-height) overflow-hidden transition-[height] duration-200 ease-out data-ending-style:h-0 data-starting-style:h-0 motion-reduce:transition-none">
                                    <Stepper value=Signal::derive(move || if phase.get() == 3 { task.get() } else if 3 < phase.get() { 6 } else { 0 }) on_value_change=move |next| { if phase.get_untracked() == 3 { task.set(next) } } orientation=Orientation::Vertical indicators=StepIndicators::default().completed(|| view! {
                                            <Icon icon=lucide::CHECK_ICON decorative=false stroke_width="2.88" class="size-2.5 *:stroke-[2.88]" attr:aria-hidden="true" />
                                        }).inactive(|| view! {
                                            <Icon icon=lucide::CIRCLE_DASHED_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                                        }).loading(|| view! {
                                            <svg viewBox="0 0 14 14" fill="none" stroke-width="1.2" class="size-3.5" aria-hidden="true" inner_html={r##"<circle cx="7" cy="7" r="6" pathLength="40" stroke-dasharray="3 1" transform="rotate(-54 7 7)" class="stroke-ring/80" /><circle cx="7" cy="7" r="6" pathLength="360" stroke-dasharray="140 220" stroke-dashoffset="118" class="origin-center stroke-blue-500 motion-safe:animate-spin" />"##} />
                                        }) class="mt-2.5" attr:aria-label="Implementation tasks">
                                        <StepperNav class="w-full">
                                            <StepperItem step=1 loading=true class="items-stretch">
                                                <StepperTrigger id="c-stepper-43-id-task-3-1" controls="c-stepper-43-id-panel" class="data-[state=active]:bg-background relative h-7 gap-2 rounded-none ps-7.5 pe-2 text-start before:absolute before:inset-y-1.25 before:start-0 before:w-0.75 before:rounded-e-full focus-visible:ring-inset data-[state=active]:before:bg-blue-500">
                                                    <StepperIndicator class="text-ring/60 data-[state=completed]:border-success data-[state=completed]:bg-success/10 data-[state=completed]:text-success size-3.5 bg-transparent data-[state=active]:bg-transparent data-[state=completed]:border" />
                                                    <StepperTitle class="data-[state=inactive]:text-muted-foreground min-w-0 flex-1 truncate leading-5">
                                                        "Configure Solution"
                                                    </StepperTitle>
                                                    {move || ((if phase.get() == 3 { 1 < task.get() } else { 3 < phase.get() }) || phase.get() == 3 && task.get() == 1).then(|| view! {
                                                            <span class="sr-only">
                                                                {move || if if phase.get() == 3 { 1 < task.get() } else { 3 < phase.get() } { Some(", completed") } else if phase.get() == 3 && task.get() == 1 { Some(", in progress") } else { None }}
                                                            </span>
                                                    })}
                                                </StepperTrigger>
                                            </StepperItem>
                                            <StepperItem step=2 loading=true class="items-stretch">
                                                <StepperTrigger id="c-stepper-43-id-task-3-2" controls="c-stepper-43-id-panel" class="data-[state=active]:bg-background relative h-7 gap-2 rounded-none ps-7.5 pe-2 text-start before:absolute before:inset-y-1.25 before:start-0 before:w-0.75 before:rounded-e-full focus-visible:ring-inset data-[state=active]:before:bg-blue-500">
                                                    <StepperIndicator class="text-ring/60 data-[state=completed]:border-success data-[state=completed]:bg-success/10 data-[state=completed]:text-success size-3.5 bg-transparent data-[state=active]:bg-transparent data-[state=completed]:border" />
                                                    <StepperTitle class="data-[state=inactive]:text-muted-foreground min-w-0 flex-1 truncate leading-5">
                                                        "Connect Systems"
                                                    </StepperTitle>
                                                    {move || ((if phase.get() == 3 { 2 < task.get() } else { 3 < phase.get() }) || phase.get() == 3 && task.get() == 2).then(|| view! {
                                                            <span class="sr-only">
                                                                {move || if if phase.get() == 3 { 2 < task.get() } else { 3 < phase.get() } { Some(", completed") } else if phase.get() == 3 && task.get() == 2 { Some(", in progress") } else { None }}
                                                            </span>
                                                    })}
                                                </StepperTrigger>
                                            </StepperItem>
                                            <StepperItem step=3 loading=true class="items-stretch">
                                                <StepperTrigger id="c-stepper-43-id-task-3-3" controls="c-stepper-43-id-panel" class="data-[state=active]:bg-background relative h-7 gap-2 rounded-none ps-7.5 pe-2 text-start before:absolute before:inset-y-1.25 before:start-0 before:w-0.75 before:rounded-e-full focus-visible:ring-inset data-[state=active]:before:bg-blue-500">
                                                    <StepperIndicator class="text-ring/60 data-[state=completed]:border-success data-[state=completed]:bg-success/10 data-[state=completed]:text-success size-3.5 bg-transparent data-[state=active]:bg-transparent data-[state=completed]:border" />
                                                    <StepperTitle class="data-[state=inactive]:text-muted-foreground min-w-0 flex-1 truncate leading-5">
                                                        "Apply Changes"
                                                    </StepperTitle>
                                                    {move || ((if phase.get() == 3 { 3 < task.get() } else { 3 < phase.get() }) || phase.get() == 3 && task.get() == 3).then(|| view! {
                                                            <span class="sr-only">
                                                                {move || if if phase.get() == 3 { 3 < task.get() } else { 3 < phase.get() } { Some(", completed") } else if phase.get() == 3 && task.get() == 3 { Some(", in progress") } else { None }}
                                                            </span>
                                                    })}
                                                </StepperTrigger>
                                            </StepperItem>
                                            <StepperItem step=4 loading=true class="items-stretch">
                                                <StepperTrigger id="c-stepper-43-id-task-3-4" controls="c-stepper-43-id-panel" class="data-[state=active]:bg-background relative h-7 gap-2 rounded-none ps-7.5 pe-2 text-start before:absolute before:inset-y-1.25 before:start-0 before:w-0.75 before:rounded-e-full focus-visible:ring-inset data-[state=active]:before:bg-blue-500">
                                                    <StepperIndicator class="text-ring/60 data-[state=completed]:border-success data-[state=completed]:bg-success/10 data-[state=completed]:text-success size-3.5 bg-transparent data-[state=active]:bg-transparent data-[state=completed]:border" />
                                                    <StepperTitle class="data-[state=inactive]:text-muted-foreground min-w-0 flex-1 truncate leading-5">
                                                        "Run Workflow"
                                                    </StepperTitle>
                                                    {move || ((if phase.get() == 3 { 4 < task.get() } else { 3 < phase.get() }) || phase.get() == 3 && task.get() == 4).then(|| view! {
                                                            <span class="sr-only">
                                                                {move || if if phase.get() == 3 { 4 < task.get() } else { 3 < phase.get() } { Some(", completed") } else if phase.get() == 3 && task.get() == 4 { Some(", in progress") } else { None }}
                                                            </span>
                                                    })}
                                                </StepperTrigger>
                                            </StepperItem>
                                            <StepperItem step=5 loading=true class="items-stretch">
                                                <StepperTrigger id="c-stepper-43-id-task-3-5" controls="c-stepper-43-id-panel" class="data-[state=active]:bg-background relative h-7 gap-2 rounded-none ps-7.5 pe-2 text-start before:absolute before:inset-y-1.25 before:start-0 before:w-0.75 before:rounded-e-full focus-visible:ring-inset data-[state=active]:before:bg-blue-500">
                                                    <StepperIndicator class="text-ring/60 data-[state=completed]:border-success data-[state=completed]:bg-success/10 data-[state=completed]:text-success size-3.5 bg-transparent data-[state=active]:bg-transparent data-[state=completed]:border" />
                                                    <StepperTitle class="data-[state=inactive]:text-muted-foreground min-w-0 flex-1 truncate leading-5">
                                                        "Prepare Output"
                                                    </StepperTitle>
                                                    {move || ((if phase.get() == 3 { 5 < task.get() } else { 3 < phase.get() }) || phase.get() == 3 && task.get() == 5).then(|| view! {
                                                            <span class="sr-only">
                                                                {move || if if phase.get() == 3 { 5 < task.get() } else { 3 < phase.get() } { Some(", completed") } else if phase.get() == 3 && task.get() == 5 { Some(", in progress") } else { None }}
                                                            </span>
                                                    })}
                                                </StepperTrigger>
                                            </StepperItem>
                                        </StepperNav>
                                    </Stepper>
                                </CollapsibleContent>
                            </Frame>
                        </Collapsible>
                    </StepperItem>
                    <StepperItem step=4 class="items-stretch">
                        <Collapsible open=Signal::derive(move || open.get() && phase.get() == 4)>
                            <Frame class=Signal::derive(move || cn!("gap-0 overflow-hidden p-2 transition-colors duration-200", if !(open.get() && phase.get() == 4) { "-m-px border-transparent bg-transparent" } else { "" }))>
                                <StepperTrigger id="c-stepper-43-id-phase-4" controls=Signal::derive(move || if open.get() && phase.get() == 4 { Some("c-stepper-43-id-tasks-4".to_string()) } else { None }) attr:aria-expanded=move || if open.get() { (phase.get() == 4).to_string() } else { "false".to_string() } on:keyup=move |ev| { if ev.key() == " " { ev.prevent_default(); } } class="relative gap-2 text-start after:absolute after:-inset-2">
                                    <StepperIndicator class="border-border bg-muted/50 text-muted-foreground data-[state=active]:border-ring/50 data-[state=active]:text-foreground data-[state=completed]:border-success data-[state=completed]:bg-success/10 data-[state=completed]:text-success size-4.5 border leading-none font-medium data-[state=active]:bg-transparent">
                                        "4"
                                    </StepperIndicator>
                                    <StepperTitle class="data-[state=inactive]:text-muted-foreground min-w-0 flex-1 truncate leading-5">
                                        "Outcome Verification"
                                    </StepperTitle>
                                    {move || (4 < phase.get()).then(|| view! {
                                            <span class="sr-only">", completed"</span>
                                    })}
                                    <Icon icon=lucide::CHEVRON_RIGHT_ICON decorative=false class=Signal::derive(move || cn!("size-3.5 shrink-0 transition-transform", if open.get() && phase.get() == 4 { "text-foreground rotate-90" } else { "text-ring rtl:rotate-180" })) attr:aria-hidden="true" />
                                </StepperTrigger>
                                <CollapsibleContent id="c-stepper-43-id-tasks-4" class="-mx-2 h-(--collapsible-panel-height) overflow-hidden transition-[height] duration-200 ease-out data-ending-style:h-0 data-starting-style:h-0 motion-reduce:transition-none">
                                    <Stepper value=Signal::derive(move || if phase.get() == 4 { task.get() } else if 4 < phase.get() { 4 } else { 0 }) on_value_change=move |next| { if phase.get_untracked() == 4 { task.set(next) } } orientation=Orientation::Vertical indicators=StepIndicators::default().completed(|| view! {
                                            <Icon icon=lucide::CHECK_ICON decorative=false stroke_width="2.88" class="size-2.5 *:stroke-[2.88]" attr:aria-hidden="true" />
                                        }).inactive(|| view! {
                                            <Icon icon=lucide::CIRCLE_DASHED_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                                        }).loading(|| view! {
                                            <svg viewBox="0 0 14 14" fill="none" stroke-width="1.2" class="size-3.5" aria-hidden="true" inner_html={r##"<circle cx="7" cy="7" r="6" pathLength="40" stroke-dasharray="3 1" transform="rotate(-54 7 7)" class="stroke-ring/80" /><circle cx="7" cy="7" r="6" pathLength="360" stroke-dasharray="140 220" stroke-dashoffset="118" class="origin-center stroke-blue-500 motion-safe:animate-spin" />"##} />
                                        }) class="mt-2.5" attr:aria-label="Outcome Verification tasks">
                                        <StepperNav class="w-full">
                                            <StepperItem step=1 loading=true class="items-stretch">
                                                <StepperTrigger id="c-stepper-43-id-task-4-1" controls="c-stepper-43-id-panel" class="data-[state=active]:bg-background relative h-7 gap-2 rounded-none ps-7.5 pe-2 text-start before:absolute before:inset-y-1.25 before:start-0 before:w-0.75 before:rounded-e-full focus-visible:ring-inset data-[state=active]:before:bg-blue-500">
                                                    <StepperIndicator class="text-ring/60 data-[state=completed]:border-success data-[state=completed]:bg-success/10 data-[state=completed]:text-success size-3.5 bg-transparent data-[state=active]:bg-transparent data-[state=completed]:border" />
                                                    <StepperTitle class="data-[state=inactive]:text-muted-foreground min-w-0 flex-1 truncate leading-5">
                                                        "Run Tests"
                                                    </StepperTitle>
                                                    {move || ((if phase.get() == 4 { 1 < task.get() } else { 4 < phase.get() }) || phase.get() == 4 && task.get() == 1).then(|| view! {
                                                            <span class="sr-only">
                                                                {move || if if phase.get() == 4 { 1 < task.get() } else { 4 < phase.get() } { Some(", completed") } else if phase.get() == 4 && task.get() == 1 { Some(", in progress") } else { None }}
                                                            </span>
                                                    })}
                                                </StepperTrigger>
                                            </StepperItem>
                                            <StepperItem step=2 loading=true class="items-stretch">
                                                <StepperTrigger id="c-stepper-43-id-task-4-2" controls="c-stepper-43-id-panel" class="data-[state=active]:bg-background relative h-7 gap-2 rounded-none ps-7.5 pe-2 text-start before:absolute before:inset-y-1.25 before:start-0 before:w-0.75 before:rounded-e-full focus-visible:ring-inset data-[state=active]:before:bg-blue-500">
                                                    <StepperIndicator class="text-ring/60 data-[state=completed]:border-success data-[state=completed]:bg-success/10 data-[state=completed]:text-success size-3.5 bg-transparent data-[state=active]:bg-transparent data-[state=completed]:border" />
                                                    <StepperTitle class="data-[state=inactive]:text-muted-foreground min-w-0 flex-1 truncate leading-5">
                                                        "Validate Results"
                                                    </StepperTitle>
                                                    {move || ((if phase.get() == 4 { 2 < task.get() } else { 4 < phase.get() }) || phase.get() == 4 && task.get() == 2).then(|| view! {
                                                            <span class="sr-only">
                                                                {move || if if phase.get() == 4 { 2 < task.get() } else { 4 < phase.get() } { Some(", completed") } else if phase.get() == 4 && task.get() == 2 { Some(", in progress") } else { None }}
                                                            </span>
                                                    })}
                                                </StepperTrigger>
                                            </StepperItem>
                                            <StepperItem step=3 loading=true class="items-stretch">
                                                <StepperTrigger id="c-stepper-43-id-task-4-3" controls="c-stepper-43-id-panel" class="data-[state=active]:bg-background relative h-7 gap-2 rounded-none ps-7.5 pe-2 text-start before:absolute before:inset-y-1.25 before:start-0 before:w-0.75 before:rounded-e-full focus-visible:ring-inset data-[state=active]:before:bg-blue-500">
                                                    <StepperIndicator class="text-ring/60 data-[state=completed]:border-success data-[state=completed]:bg-success/10 data-[state=completed]:text-success size-3.5 bg-transparent data-[state=active]:bg-transparent data-[state=completed]:border" />
                                                    <StepperTitle class="data-[state=inactive]:text-muted-foreground min-w-0 flex-1 truncate leading-5">
                                                        "Confirm with Customer"
                                                    </StepperTitle>
                                                    {move || ((if phase.get() == 4 { 3 < task.get() } else { 4 < phase.get() }) || phase.get() == 4 && task.get() == 3).then(|| view! {
                                                            <span class="sr-only">
                                                                {move || if if phase.get() == 4 { 3 < task.get() } else { 4 < phase.get() } { Some(", completed") } else if phase.get() == 4 && task.get() == 3 { Some(", in progress") } else { None }}
                                                            </span>
                                                    })}
                                                </StepperTrigger>
                                            </StepperItem>
                                        </StepperNav>
                                    </Stepper>
                                </CollapsibleContent>
                            </Frame>
                        </Collapsible>
                    </StepperItem>
                    <StepperItem step=5 class="items-stretch">
                        <Collapsible open=Signal::derive(move || open.get() && phase.get() == 5)>
                            <Frame class=Signal::derive(move || cn!("gap-0 overflow-hidden p-2 transition-colors duration-200", if !(open.get() && phase.get() == 5) { "-m-px border-transparent bg-transparent" } else { "" }))>
                                <StepperTrigger tabindex=Signal::derive(move || if phase.get() > 5 { Some(0) } else { None }) id="c-stepper-43-id-phase-5" controls=Signal::derive(move || if open.get() && phase.get() == 5 { Some("c-stepper-43-id-tasks-5".to_string()) } else { None }) attr:aria-expanded=move || if open.get() { (phase.get() == 5).to_string() } else { "false".to_string() } on:keyup=move |ev| { if ev.key() == " " { ev.prevent_default(); } } class="relative gap-2 text-start after:absolute after:-inset-2">
                                    <StepperIndicator class="border-border bg-muted/50 text-muted-foreground data-[state=active]:border-ring/50 data-[state=active]:text-foreground data-[state=completed]:border-success data-[state=completed]:bg-success/10 data-[state=completed]:text-success size-4.5 border leading-none font-medium data-[state=active]:bg-transparent">
                                        "5"
                                    </StepperIndicator>
                                    <StepperTitle class="data-[state=inactive]:text-muted-foreground min-w-0 flex-1 truncate leading-5">
                                        "Final Summary"
                                    </StepperTitle>
                                    {move || (5 < phase.get()).then(|| view! {
                                            <span class="sr-only">", completed"</span>
                                    })}
                                    <Icon icon=lucide::CHEVRON_RIGHT_ICON decorative=false class=Signal::derive(move || cn!("size-3.5 shrink-0 transition-transform", if open.get() && phase.get() == 5 { "text-foreground rotate-90" } else { "text-ring rtl:rotate-180" })) attr:aria-hidden="true" />
                                </StepperTrigger>
                                <CollapsibleContent id="c-stepper-43-id-tasks-5" class="-mx-2 h-(--collapsible-panel-height) overflow-hidden transition-[height] duration-200 ease-out data-ending-style:h-0 data-starting-style:h-0 motion-reduce:transition-none">
                                    <Stepper value=Signal::derive(move || if phase.get() == 5 { task.get() } else if 5 < phase.get() { 4 } else { 0 }) on_value_change=move |next| { if phase.get_untracked() == 5 { task.set(next) } } orientation=Orientation::Vertical indicators=StepIndicators::default().completed(|| view! {
                                            <Icon icon=lucide::CHECK_ICON decorative=false stroke_width="2.88" class="size-2.5 *:stroke-[2.88]" attr:aria-hidden="true" />
                                        }).inactive(|| view! {
                                            <Icon icon=lucide::CIRCLE_DASHED_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                                        }).loading(|| view! {
                                            <svg viewBox="0 0 14 14" fill="none" stroke-width="1.2" class="size-3.5" aria-hidden="true" inner_html={r##"<circle cx="7" cy="7" r="6" pathLength="40" stroke-dasharray="3 1" transform="rotate(-54 7 7)" class="stroke-ring/80" /><circle cx="7" cy="7" r="6" pathLength="360" stroke-dasharray="140 220" stroke-dashoffset="118" class="origin-center stroke-blue-500 motion-safe:animate-spin" />"##} />
                                        }) class="mt-2.5" attr:aria-label="Final Summary tasks">
                                        <StepperNav class="w-full">
                                            <StepperItem step=1 loading=true class="items-stretch">
                                                <StepperTrigger id="c-stepper-43-id-task-5-1" controls="c-stepper-43-id-panel" class="data-[state=active]:bg-background relative h-7 gap-2 rounded-none ps-7.5 pe-2 text-start before:absolute before:inset-y-1.25 before:start-0 before:w-0.75 before:rounded-e-full focus-visible:ring-inset data-[state=active]:before:bg-blue-500">
                                                    <StepperIndicator class="text-ring/60 data-[state=completed]:border-success data-[state=completed]:bg-success/10 data-[state=completed]:text-success size-3.5 bg-transparent data-[state=active]:bg-transparent data-[state=completed]:border" />
                                                    <StepperTitle class="data-[state=inactive]:text-muted-foreground min-w-0 flex-1 truncate leading-5">
                                                        "Write Summary"
                                                    </StepperTitle>
                                                    {move || ((if phase.get() == 5 { 1 < task.get() } else { 5 < phase.get() }) || phase.get() == 5 && task.get() == 1).then(|| view! {
                                                            <span class="sr-only">
                                                                {move || if if phase.get() == 5 { 1 < task.get() } else { 5 < phase.get() } { Some(", completed") } else if phase.get() == 5 && task.get() == 1 { Some(", in progress") } else { None }}
                                                            </span>
                                                    })}
                                                </StepperTrigger>
                                            </StepperItem>
                                            <StepperItem step=2 loading=true class="items-stretch">
                                                <StepperTrigger id="c-stepper-43-id-task-5-2" controls="c-stepper-43-id-panel" class="data-[state=active]:bg-background relative h-7 gap-2 rounded-none ps-7.5 pe-2 text-start before:absolute before:inset-y-1.25 before:start-0 before:w-0.75 before:rounded-e-full focus-visible:ring-inset data-[state=active]:before:bg-blue-500">
                                                    <StepperIndicator class="text-ring/60 data-[state=completed]:border-success data-[state=completed]:bg-success/10 data-[state=completed]:text-success size-3.5 bg-transparent data-[state=active]:bg-transparent data-[state=completed]:border" />
                                                    <StepperTitle class="data-[state=inactive]:text-muted-foreground min-w-0 flex-1 truncate leading-5">
                                                        "Share Report"
                                                    </StepperTitle>
                                                    {move || ((if phase.get() == 5 { 2 < task.get() } else { 5 < phase.get() }) || phase.get() == 5 && task.get() == 2).then(|| view! {
                                                            <span class="sr-only">
                                                                {move || if if phase.get() == 5 { 2 < task.get() } else { 5 < phase.get() } { Some(", completed") } else if phase.get() == 5 && task.get() == 2 { Some(", in progress") } else { None }}
                                                            </span>
                                                    })}
                                                </StepperTrigger>
                                            </StepperItem>
                                            <StepperItem step=3 loading=true class="items-stretch">
                                                <StepperTrigger id="c-stepper-43-id-task-5-3" controls="c-stepper-43-id-panel" class="data-[state=active]:bg-background relative h-7 gap-2 rounded-none ps-7.5 pe-2 text-start before:absolute before:inset-y-1.25 before:start-0 before:w-0.75 before:rounded-e-full focus-visible:ring-inset data-[state=active]:before:bg-blue-500">
                                                    <StepperIndicator class="text-ring/60 data-[state=completed]:border-success data-[state=completed]:bg-success/10 data-[state=completed]:text-success size-3.5 bg-transparent data-[state=active]:bg-transparent data-[state=completed]:border" />
                                                    <StepperTitle class="data-[state=inactive]:text-muted-foreground min-w-0 flex-1 truncate leading-5">
                                                        "Close Ticket"
                                                    </StepperTitle>
                                                    {move || ((if phase.get() == 5 { 3 < task.get() } else { 5 < phase.get() }) || phase.get() == 5 && task.get() == 3).then(|| view! {
                                                            <span class="sr-only">
                                                                {move || if if phase.get() == 5 { 3 < task.get() } else { 5 < phase.get() } { Some(", completed") } else if phase.get() == 5 && task.get() == 3 { Some(", in progress") } else { None }}
                                                            </span>
                                                    })}
                                                </StepperTrigger>
                                            </StepperItem>
                                        </StepperNav>
                                    </Stepper>
                                </CollapsibleContent>
                            </Frame>
                        </Collapsible>
                    </StepperItem>
                </StepperNav>
                <Separator attr:aria-hidden="true" class="@md:hidden" />
                <Separator attr:aria-hidden="true" orientation=Orientation::Vertical class="hidden @md:block" />
                <div class="flex min-w-0 flex-1 flex-col gap-3 px-2 text-start @md:px-0 @md:pt-2">
                    <StepperPanel>
                        <StepperContent value=1>
                            <div id="c-stepper-43-id-panel">
                                <p class="text-muted-foreground text-xs">
                                    "Resolution Planning"
                                    {", task "}
                                    {move || task.get().to_string()}
                                    " of "
                                    {"3"}
                                </p>
                                <p class="text-sm font-medium">
                                    {move || if task.get() - 1 == 0 { "Review Ticket" } else if task.get() - 1 == 1 { "Find Root Cause" } else { "Draft Plan" }}
                                </p>
                            </div>
                        </StepperContent>
                        <StepperContent value=2>
                            <div id="c-stepper-43-id-panel">
                                <p class="text-muted-foreground text-xs">
                                    "Scope Alignment"
                                    {", task "}
                                    {move || task.get().to_string()}
                                    " of "
                                    {"3"}
                                </p>
                                <p class="text-sm font-medium">
                                    {move || if task.get() - 1 == 0 { "Confirm Impact" } else if task.get() - 1 == 1 { "Agree on Scope" } else { "Assign Owners" }}
                                </p>
                            </div>
                        </StepperContent>
                        <StepperContent value=3>
                            <div id="c-stepper-43-id-panel">
                                <p class="text-muted-foreground text-xs">
                                    "Implementation"
                                    {", task "}
                                    {move || task.get().to_string()}
                                    " of "
                                    {"5"}
                                </p>
                                <p class="text-sm font-medium">
                                    {move || if task.get() - 1 == 0 { "Configure Solution" } else if task.get() - 1 == 1 { "Connect Systems" } else if task.get() - 1 == 2 { "Apply Changes" } else if task.get() - 1 == 3 { "Run Workflow" } else { "Prepare Output" }}
                                </p>
                            </div>
                        </StepperContent>
                        <StepperContent value=4>
                            <div id="c-stepper-43-id-panel">
                                <p class="text-muted-foreground text-xs">
                                    "Outcome Verification"
                                    {", task "}
                                    {move || task.get().to_string()}
                                    " of "
                                    {"3"}
                                </p>
                                <p class="text-sm font-medium">
                                    {move || if task.get() - 1 == 0 { "Run Tests" } else if task.get() - 1 == 1 { "Validate Results" } else { "Confirm with Customer" }}
                                </p>
                            </div>
                        </StepperContent>
                        <StepperContent value=5>
                            <div id="c-stepper-43-id-panel">
                                <p class="text-muted-foreground text-xs">
                                    "Final Summary"
                                    {", task "}
                                    {move || task.get().to_string()}
                                    " of "
                                    {"3"}
                                </p>
                                <p class="text-sm font-medium">
                                    {move || if task.get() - 1 == 0 { "Write Summary" } else if task.get() - 1 == 1 { "Share Report" } else { "Close Ticket" }}
                                </p>
                            </div>
                        </StepperContent>
                        <StepperContent value=6>
                            <div id="c-stepper-43-id-panel">
                                <p class="text-muted-foreground text-xs">
                                    "All "
                                    {"5"}
                                    {" phases done"}
                                </p>
                                <p class="text-sm font-medium">"Ticket resolved"</p>
                            </div>
                        </StepperContent>
                    </StepperPanel>
                    <div class="flex justify-start gap-2">
                        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm disabled=Signal::derive(move || phase.get() == 1 && task.get() == 1) on:click=move |_| { if task.get() > 1 {
                                    let to_phase = phase.get();
                                    let to_task = task.get() - 1;
                                    phase.set(to_phase);
                                    task.set(to_task);
                                    open.set(true);
                                    if to_phase == 1 && to_task == 1 { let _ = next_ref.get_untracked().map(|el| el.focus()); }
                                    if to_phase > 5 { let _ = prev_ref.get_untracked().map(|el| el.focus()); }
                                } else {
                                    let to_phase = phase.get() - 1;
                                    task.set(if phase.get() - 2 == 0 { 3 } else if phase.get() - 2 == 1 { 3 } else if phase.get() - 2 == 2 { 5 } else { 3 });
                                    phase.set(to_phase);
                                    open.set(true);
                                    if to_phase > 5 { let _ = prev_ref.get_untracked().map(|el| el.focus()); }
                            } } {..} node_ref=prev_ref>
                            "Previous"
                        </Button>
                        <Button variant=ButtonVariant::Outline size=ButtonSize::Sm disabled=Signal::derive(move || phase.get() > 5) on:click=move |_| { if if phase.get() - 1 == 0 { task.get() < 3 } else { if phase.get() - 1 == 1 { task.get() < 3 } else { if phase.get() - 1 == 2 { task.get() < 5 } else { task.get() < 3 } } } {
                                    let to_phase = phase.get();
                                    let to_task = task.get() + 1;
                                    phase.set(to_phase);
                                    task.set(to_task);
                                    open.set(true);
                                    if to_phase == 1 && to_task == 1 { let _ = next_ref.get_untracked().map(|el| el.focus()); }
                                    if to_phase > 5 { let _ = prev_ref.get_untracked().map(|el| el.focus()); }
                                } else {
                                    let to_phase = phase.get() + 1;
                                    phase.set(to_phase);
                                    task.set(1);
                                    open.set(true);
                                    if to_phase == 1 { let _ = next_ref.get_untracked().map(|el| el.focus()); }
                                    if to_phase > 5 { let _ = prev_ref.get_untracked().map(|el| el.focus()); }
                            } } {..} node_ref=next_ref>
                            "Next"
                        </Button>
                    </div>
                </div>
            </div>
        </Stepper>
    }
}
