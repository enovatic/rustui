use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CStepper28() -> impl IntoView {
    let current = RwSignal::new(4);
    let prev_ref = NodeRef::<leptos::html::Button>::new();
    let next_ref = NodeRef::<leptos::html::Button>::new();
    view! {
        <Stepper value=current on_value_change=move |next| current.set(next) class="@container max-w-200" attr:aria-labelledby="c-stepper-28-id">
            <div class="mb-4 flex flex-wrap items-baseline justify-between gap-x-6 gap-y-3">
                <p id="c-stepper-28-id" class="text-sm font-medium">"Onboarding"</p>
                <StepperNav class="order-last flex-wrap gap-y-2.5 @3xl:order-none @3xl:flex-1 @3xl:justify-center">
                    <StepperItem step=1 class="not-last:flex-none">
                        <StepperTrigger class="-mx-1.5 -my-1.25 px-1.5 py-1.25">
                            <StepperTitle class="text-muted-foreground data-[state=active]:text-foreground whitespace-nowrap">
                                "Registration"
                            </StepperTitle>
                            {move || (1 < current.get()).then(|| view! {
                                    <span class="sr-only">", completed"</span>
                            })}
                        </StepperTrigger>
                        <Icon icon=lucide::CHEVRON_RIGHT_ICON decorative=false class="text-ring/50 group-data-[state=completed]/step:text-ring mx-1.5 size-3.5 rtl:rotate-180" attr:aria-hidden="true" />
                    </StepperItem>
                    <StepperItem step=2 class="not-last:flex-none">
                        <StepperTrigger class="-mx-1.5 -my-1.25 px-1.5 py-1.25">
                            <StepperTitle class="text-muted-foreground data-[state=active]:text-foreground whitespace-nowrap">
                                "Paperwork"
                            </StepperTitle>
                            {move || (2 < current.get()).then(|| view! {
                                    <span class="sr-only">", completed"</span>
                            })}
                        </StepperTrigger>
                        <Icon icon=lucide::CHEVRON_RIGHT_ICON decorative=false class="text-ring/50 group-data-[state=completed]/step:text-ring mx-1.5 size-3.5 rtl:rotate-180" attr:aria-hidden="true" />
                    </StepperItem>
                    <StepperItem step=3 class="not-last:flex-none">
                        <StepperTrigger class="-mx-1.5 -my-1.25 px-1.5 py-1.25">
                            <StepperTitle class="text-muted-foreground data-[state=active]:text-foreground whitespace-nowrap">
                                "Store Tour"
                            </StepperTitle>
                            {move || (3 < current.get()).then(|| view! {
                                    <span class="sr-only">", completed"</span>
                            })}
                        </StepperTrigger>
                        <Icon icon=lucide::CHEVRON_RIGHT_ICON decorative=false class="text-ring/50 group-data-[state=completed]/step:text-ring mx-1.5 size-3.5 rtl:rotate-180" attr:aria-hidden="true" />
                    </StepperItem>
                    <StepperItem step=4 class="not-last:flex-none">
                        <StepperTrigger class="-mx-1.5 -my-1.25 px-1.5 py-1.25">
                            <StepperTitle class="text-muted-foreground data-[state=active]:text-foreground whitespace-nowrap">
                                "Job Training"
                            </StepperTitle>
                            {move || (4 < current.get()).then(|| view! {
                                    <span class="sr-only">", completed"</span>
                            })}
                        </StepperTrigger>
                        <Icon icon=lucide::CHEVRON_RIGHT_ICON decorative=false class="text-ring/50 group-data-[state=completed]/step:text-ring mx-1.5 size-3.5 rtl:rotate-180" attr:aria-hidden="true" />
                    </StepperItem>
                    <StepperItem step=5 class="not-last:flex-none">
                        <StepperTrigger tabindex=Signal::derive(move || if current.get() > 5 { Some(0) } else { None }) class="-mx-1.5 -my-1.25 px-1.5 py-1.25">
                            <StepperTitle class="text-muted-foreground data-[state=active]:text-foreground whitespace-nowrap">
                                "First Shift"
                            </StepperTitle>
                            {move || (5 < current.get()).then(|| view! {
                                    <span class="sr-only">", completed"</span>
                            })}
                        </StepperTrigger>
                    </StepperItem>
                </StepperNav>
                <p class="text-muted-foreground flex gap-1.5 text-xs whitespace-nowrap tabular-nums">
                    <span>"Step"</span>
                    <span>
                        <span class="text-foreground">{move || current.get().min(5).to_string()}</span>
                        " "
                        <span aria-hidden="true">"/"</span>
                        <span class="sr-only">"of"</span>
                        " "
                        {"5"}
                    </span>
                </p>
            </div>
            <div aria-hidden="true" class="flex h-1 gap-1">
                <span class=move || cn!("flex-1 rounded-full", if 0 < current.get() { "bg-foreground" } else { "bg-ring/20" }) />
                <span class=move || cn!("flex-1 rounded-full", if 1 < current.get() { "bg-foreground" } else { "bg-ring/20" }) />
                <span class=move || cn!("flex-1 rounded-full", if 2 < current.get() { "bg-foreground" } else { "bg-ring/20" }) />
                <span class=move || cn!("flex-1 rounded-full", if 3 < current.get() { "bg-foreground" } else { "bg-ring/20" }) />
                <span class=move || cn!("flex-1 rounded-full", if 4 < current.get() { "bg-foreground" } else { "bg-ring/20" }) />
            </div>
            <StepperPanel class="mt-6 text-center">
                <StepperContent value=1>
                    <p class="text-sm font-medium">"Registration"</p>
                    <p class="text-muted-foreground text-sm">
                        "Create your employee login and confirm your contact details."
                    </p>
                </StepperContent>
                <StepperContent value=2>
                    <p class="text-sm font-medium">"Paperwork"</p>
                    <p class="text-muted-foreground text-sm">
                        "Sign your contract, tax forms and direct deposit details."
                    </p>
                </StepperContent>
                <StepperContent value=3>
                    <p class="text-sm font-medium">"Store Tour"</p>
                    <p class="text-muted-foreground text-sm">
                        "Walk the floor, stockroom and break room with your manager."
                    </p>
                </StepperContent>
                <StepperContent value=4>
                    <p class="text-sm font-medium">"Job Training"</p>
                    <p class="text-muted-foreground text-sm">
                        "Learn the register, returns and opening routine with a mentor."
                    </p>
                </StepperContent>
                <StepperContent value=5>
                    <p class="text-sm font-medium">"First Shift"</p>
                    <p class="text-muted-foreground text-sm">
                        "Saturday from 9:00 AM to 3:00 PM, paired with your mentor."
                    </p>
                </StepperContent>
                <StepperContent value=6>
                    <p class="text-sm font-medium">"Onboarding complete"</p>
                    <p class="text-muted-foreground text-sm">
                        "All "
                        {"5"}
                        {" steps are done, welcome to the team."}
                    </p>
                </StepperContent>
                <div class="mt-3 flex justify-center gap-2">
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm disabled=Signal::derive(move || current.get() == 1) on:click=move |_| {
                            let step = current.get() - 1;
                            current.set(step);
                            if step == 1 { let _ = next_ref.get_untracked().map(|el| el.focus()); }
                            if step > 5 { let _ = prev_ref.get_untracked().map(|el| el.focus()); }
                        } {..} node_ref=prev_ref>
                        "Previous"
                    </Button>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm disabled=Signal::derive(move || current.get() > 5) on:click=move |_| {
                            let step = current.get() + 1;
                            current.set(step);
                            if step == 1 { let _ = next_ref.get_untracked().map(|el| el.focus()); }
                            if step > 5 { let _ = prev_ref.get_untracked().map(|el| el.focus()); }
                        } {..} node_ref=next_ref>
                        "Next"
                    </Button>
                </div>
            </StepperPanel>
        </Stepper>
    }
}
