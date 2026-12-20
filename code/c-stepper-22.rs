use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CStepper22() -> impl IntoView {
    let current = RwSignal::new(2);
    let prev_ref = NodeRef::<leptos::html::Button>::new();
    let next_ref = NodeRef::<leptos::html::Button>::new();
    view! {
        <Stepper value=current on_value_change=move |next| current.set(next) indicators=StepIndicators::default().completed(|| view! {
                <Icon icon=lucide::CIRCLE_CHECK_ICON decorative=false stroke_width="2.4" class="size-3.5" attr:aria-hidden="true" />
            }).inactive(|| view! {
                <svg viewBox="0 0 14 14" fill="none" stroke="currentColor" stroke-width="1.4" aria-hidden="true" class="size-3.5" inner_html={r##"<circle cx="7" cy="7" r="6" stroke-dasharray="3 1" pathLength="36" stroke-opacity="1" />"##} />
            }).loading(|| view! {
                <svg viewBox="0 0 14 14" fill="none" stroke="currentColor" stroke-width="1.4" aria-hidden="true" class="size-3.5" inner_html={r##"<circle cx="7" cy="7" r="6" stroke-dasharray="3 1" pathLength="36" stroke-opacity="0.4" /><circle cx="7" cy="7" r="6" stroke-dasharray="39 61" stroke-dashoffset="33" pathLength="100" class="origin-center motion-safe:animate-spin" />"##} />
            }) class="@container max-w-175" attr:aria-label="Billing setup">
            <Frame class="w-full" variant=FrameVariant::Ghost>
                <FramePanel>
                    <StepperPanel class="pt-3">
                        <StepperContent value=1>
                            <div class="flex flex-col items-center text-center">
                                <IconStack attr:aria-hidden="true" class="mb-2">
                                    <Icon icon=lucide::BUILDING2_ICON class="size-4" />
                                </IconStack>
                                <p class="text-sm font-medium">"Company details"</p>
                                <p class="text-muted-foreground mt-0.5 text-sm text-balance">
                                    "Legal name and tax ID for your invoices."
                                </p>
                            </div>
                        </StepperContent>
                        <StepperContent value=2>
                            <div class="flex flex-col items-center text-center">
                                <IconStack attr:aria-hidden="true" class="mb-2">
                                    <Icon icon=lucide::CREDIT_CARD_ICON class="size-4" />
                                </IconStack>
                                <p class="text-sm font-medium">"Payment method"</p>
                                <p class="text-muted-foreground mt-0.5 text-sm text-balance">
                                    "The card charged at each renewal."
                                </p>
                            </div>
                        </StepperContent>
                        <StepperContent value=3>
                            <div class="flex flex-col items-center text-center">
                                <IconStack attr:aria-hidden="true" class="mb-2">
                                    <Icon icon=lucide::MAIL_ICON class="size-4" />
                                </IconStack>
                                <p class="text-sm font-medium">"Billing contact"</p>
                                <p class="text-muted-foreground mt-0.5 text-sm text-balance">
                                    "Who receives invoices and receipts."
                                </p>
                            </div>
                        </StepperContent>
                        <StepperContent value=4>
                            <div class="flex flex-col items-center text-center">
                                <IconStack attr:aria-hidden="true" class="mb-2">
                                    <Icon icon=lucide::CLIPBOARD_CHECK_ICON class="size-4" />
                                </IconStack>
                                <p class="text-sm font-medium">"Review"</p>
                                <p class="text-muted-foreground mt-0.5 text-sm text-balance">
                                    "Confirm the plan and start billing."
                                </p>
                            </div>
                        </StepperContent>
                        <StepperContent value=5>
                            <div class="flex flex-col items-center text-center">
                                <IconStack attr:aria-hidden="true" class="mb-2">
                                    <Icon icon=lucide::CHECK_ICON class="size-4" />
                                </IconStack>
                                <p class="text-sm font-medium">"Billing ready"</p>
                                <p class="text-muted-foreground mt-0.5 text-sm text-balance">
                                    "Invoices start with your next renewal."
                                </p>
                            </div>
                        </StepperContent>
                    </StepperPanel>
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
                    <div class="-mx-(--frame-panel-px) mt-4 -mb-(--frame-panel-py) flex">
                        <StepperNav>
                            <StepperItem step=1 loading=true class="min-w-0 flex-1">
                                <StepperTrigger attr:aria-label=move || if 1 < current.get() { "Step 1: Company details, completed" } else if current.get() == 1 { "Step 1: Company details, in progress" } else { "Step 1: Company details" } class="min-w-0 flex-1 rounded-none focus-visible:ring-inset">
                                    <span class=cn!("flex h-9.5 min-w-0 flex-1 flex-col justify-between pt-2", "text-info")>
                                        <span class="flex items-center justify-between gap-1 px-3 whitespace-nowrap">
                                            <StepperTitle class="text-current/60 data-[state=active]:text-current">
                                                <span class="@max-md:hidden">"Step "</span>
                                                "1"
                                            </StepperTitle>
                                            <StepperIndicator class="size-3.5 bg-transparent text-current opacity-40 data-[state=active]:bg-transparent data-[state=active]:text-current data-[state=active]:opacity-100 data-[state=completed]:bg-transparent data-[state=completed]:text-current" />
                                        </span>
                                        <span aria-hidden="true" class="h-1 bg-current transition-all group-data-[state=active]/step:h-2 group-data-[state=active]/step:rounded-t-[min(calc(var(--radius-sm)-2px),var(--frame-panel-radius))]" />
                                    </span>
                                </StepperTrigger>
                            </StepperItem>
                            <StepperItem step=2 loading=true class="min-w-0 flex-1">
                                <StepperTrigger attr:aria-label=move || if 2 < current.get() { "Step 2: Payment method, completed" } else if current.get() == 2 { "Step 2: Payment method, in progress" } else { "Step 2: Payment method" } class="min-w-0 flex-1 rounded-none focus-visible:ring-inset">
                                    <span class=cn!("flex h-9.5 min-w-0 flex-1 flex-col justify-between pt-2", "text-warning")>
                                        <span class="flex items-center justify-between gap-1 px-3 whitespace-nowrap">
                                            <StepperTitle class="text-current/60 data-[state=active]:text-current">
                                                <span class="@max-md:hidden">"Step "</span>
                                                "2"
                                            </StepperTitle>
                                            <StepperIndicator class="size-3.5 bg-transparent text-current opacity-40 data-[state=active]:bg-transparent data-[state=active]:text-current data-[state=active]:opacity-100 data-[state=completed]:bg-transparent data-[state=completed]:text-current" />
                                        </span>
                                        <span aria-hidden="true" class="h-1 bg-current transition-all group-data-[state=active]/step:h-2 group-data-[state=active]/step:rounded-t-[min(calc(var(--radius-sm)-2px),var(--frame-panel-radius))]" />
                                    </span>
                                </StepperTrigger>
                            </StepperItem>
                            <StepperItem step=3 loading=true class="min-w-0 flex-1">
                                <StepperTrigger attr:aria-label=move || if 3 < current.get() { "Step 3: Billing contact, completed" } else if current.get() == 3 { "Step 3: Billing contact, in progress" } else { "Step 3: Billing contact" } class="min-w-0 flex-1 rounded-none focus-visible:ring-inset">
                                    <span class=cn!("flex h-9.5 min-w-0 flex-1 flex-col justify-between pt-2", "text-blue-500")>
                                        <span class="flex items-center justify-between gap-1 px-3 whitespace-nowrap">
                                            <StepperTitle class="text-current/60 data-[state=active]:text-current">
                                                <span class="@max-md:hidden">"Step "</span>
                                                "3"
                                            </StepperTitle>
                                            <StepperIndicator class="size-3.5 bg-transparent text-current opacity-40 data-[state=active]:bg-transparent data-[state=active]:text-current data-[state=active]:opacity-100 data-[state=completed]:bg-transparent data-[state=completed]:text-current" />
                                        </span>
                                        <span aria-hidden="true" class="h-1 bg-current transition-all group-data-[state=active]/step:h-2 group-data-[state=active]/step:rounded-t-[min(calc(var(--radius-sm)-2px),var(--frame-panel-radius))]" />
                                    </span>
                                </StepperTrigger>
                            </StepperItem>
                            <StepperItem step=4 loading=true class="min-w-0 flex-1">
                                <StepperTrigger tabindex=Signal::derive(move || if current.get() > 4 { Some(0) } else { None }) attr:aria-label=move || if 4 < current.get() { "Step 4: Review, completed" } else if current.get() == 4 { "Step 4: Review, in progress" } else { "Step 4: Review" } class="min-w-0 flex-1 rounded-none focus-visible:ring-inset">
                                    <span class=cn!("flex h-9.5 min-w-0 flex-1 flex-col justify-between pt-2", "text-success")>
                                        <span class="flex items-center justify-between gap-1 px-3 whitespace-nowrap">
                                            <StepperTitle class="text-current/60 data-[state=active]:text-current">
                                                <span class="@max-md:hidden">"Step "</span>
                                                "4"
                                            </StepperTitle>
                                            <StepperIndicator class="size-3.5 bg-transparent text-current opacity-40 data-[state=active]:bg-transparent data-[state=active]:text-current data-[state=active]:opacity-100 data-[state=completed]:bg-transparent data-[state=completed]:text-current" />
                                        </span>
                                        <span aria-hidden="true" class="h-1 bg-current transition-all group-data-[state=active]/step:h-2 group-data-[state=active]/step:rounded-t-[min(calc(var(--radius-sm)-2px),var(--frame-panel-radius))]" />
                                    </span>
                                </StepperTrigger>
                            </StepperItem>
                        </StepperNav>
                    </div>
                </FramePanel>
            </Frame>
        </Stepper>
    }
}
