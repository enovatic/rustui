use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CStepper17() -> impl IntoView {
    let current = RwSignal::new(4);
    let prev_ref = NodeRef::<leptos::html::Button>::new();
    let next_ref = NodeRef::<leptos::html::Button>::new();
    view! {
        <Stepper value=current on_value_change=move |next| current.set(next) indicators=StepIndicators::default().completed(|| view! {
                <span class="bg-success flex size-3 items-center justify-center rounded-full text-white">
                    <Icon icon=lucide::CHECK_ICON decorative=false class="size-2.5" attr:aria-hidden="true" />
                </span>
            }).inactive(|| view! {
                <span class="bg-ring/80 flex size-3 items-center justify-center rounded-full text-white">
                    <Icon icon=lucide::CIRCLE_DASHED_ICON decorative=false class="size-2" attr:aria-hidden="true" />
                </span>
            }).loading(|| view! {
                <span class="relative flex size-4 items-center justify-center">
                    <svg viewBox="0 0 16 16" fill="none" stroke-width="1" aria-hidden="true" class="absolute inset-0 size-full" inner_html={r##"<circle cx="8" cy="8" r="7" pathLength="44" stroke-dasharray="3 1" class="stroke-ring/50" /><circle cx="8" cy="8" r="7" pathLength="44" stroke-width="2" stroke-linecap="round" stroke-dasharray="15 29" class="stroke-success origin-center motion-safe:animate-spin" />"##} />
                    <span class="bg-ring/80 size-2.5 rounded-full" />
                </span>
            }) class="max-w-60 space-y-6" attr:aria-label="Workspace setup">
            <StepperNav>
                <StepperItem step=1 loading=true>
                    <StepperTrigger attr:aria-label="Step 1: Account" class="relative after:absolute after:-inset-1">
                        <StepperIndicator class="border-ring/80 data-[state=completed]:border-success size-4 border bg-transparent data-[state=active]:border-0 data-[state=active]:bg-transparent data-[state=completed]:bg-transparent" />
                    </StepperTrigger>
                    <StepperSeparator class=Signal::derive(move || cn!("from-ring/80 to-ring/80 data-[state=completed]:from-success bg-transparent bg-linear-to-r to-70% mask-[radial-gradient(circle_closest-side,#000_90%,transparent)] mask-size-[0.375rem_0.1875rem] mask-repeat-space group-data-[orientation=horizontal]/stepper-nav:h-0.75 rtl:bg-linear-to-l", if 2 < current.get() { "to-success" } else { "data-[state=completed]:to-ring" })) />
                </StepperItem>
                <StepperItem step=2 loading=true>
                    <StepperTrigger attr:aria-label="Step 2: Workspace" class="relative after:absolute after:-inset-1">
                        <StepperIndicator class="border-ring/80 data-[state=completed]:border-success size-4 border bg-transparent data-[state=active]:border-0 data-[state=active]:bg-transparent data-[state=completed]:bg-transparent" />
                    </StepperTrigger>
                    <StepperSeparator class=Signal::derive(move || cn!("from-ring/80 to-ring/80 data-[state=completed]:from-success bg-transparent bg-linear-to-r to-70% mask-[radial-gradient(circle_closest-side,#000_90%,transparent)] mask-size-[0.375rem_0.1875rem] mask-repeat-space group-data-[orientation=horizontal]/stepper-nav:h-0.75 rtl:bg-linear-to-l", if 3 < current.get() { "to-success" } else { "data-[state=completed]:to-ring" })) />
                </StepperItem>
                <StepperItem step=3 loading=true>
                    <StepperTrigger attr:aria-label="Step 3: Team" class="relative after:absolute after:-inset-1">
                        <StepperIndicator class="border-ring/80 data-[state=completed]:border-success size-4 border bg-transparent data-[state=active]:border-0 data-[state=active]:bg-transparent data-[state=completed]:bg-transparent" />
                    </StepperTrigger>
                    <StepperSeparator class=Signal::derive(move || cn!("from-ring/80 to-ring/80 data-[state=completed]:from-success bg-transparent bg-linear-to-r to-70% mask-[radial-gradient(circle_closest-side,#000_90%,transparent)] mask-size-[0.375rem_0.1875rem] mask-repeat-space group-data-[orientation=horizontal]/stepper-nav:h-0.75 rtl:bg-linear-to-l", if 4 < current.get() { "to-success" } else { "data-[state=completed]:to-ring" })) />
                </StepperItem>
                <StepperItem step=4 loading=true>
                    <StepperTrigger attr:aria-label="Step 4: Billing" class="relative after:absolute after:-inset-1">
                        <StepperIndicator class="border-ring/80 data-[state=completed]:border-success size-4 border bg-transparent data-[state=active]:border-0 data-[state=active]:bg-transparent data-[state=completed]:bg-transparent" />
                    </StepperTrigger>
                    <StepperSeparator class=Signal::derive(move || cn!("from-ring/80 to-ring/80 data-[state=completed]:from-success bg-transparent bg-linear-to-r to-70% mask-[radial-gradient(circle_closest-side,#000_90%,transparent)] mask-size-[0.375rem_0.1875rem] mask-repeat-space group-data-[orientation=horizontal]/stepper-nav:h-0.75 rtl:bg-linear-to-l", if 5 < current.get() { "to-success" } else { "data-[state=completed]:to-ring" })) />
                </StepperItem>
                <StepperItem step=5 loading=true>
                    <StepperTrigger tabindex=Signal::derive(move || if current.get() > 5 { Some(0) } else { None }) attr:aria-label="Step 5: Review" class="relative after:absolute after:-inset-1">
                        <StepperIndicator class="border-ring/80 data-[state=completed]:border-success size-4 border bg-transparent data-[state=active]:border-0 data-[state=active]:bg-transparent data-[state=completed]:bg-transparent" />
                    </StepperTrigger>
                </StepperItem>
            </StepperNav>
            <StepperPanel class="text-center">
                <StepperContent value=1>
                    <p class="text-muted-foreground text-xs">
                        "Step "
                        {"1"}
                        {" of "}
                        {"5"}
                    </p>
                    <p class="text-sm font-medium">"Account"</p>
                    <p class="text-muted-foreground text-sm">"Create your login"</p>
                </StepperContent>
                <StepperContent value=2>
                    <p class="text-muted-foreground text-xs">
                        "Step "
                        {"2"}
                        {" of "}
                        {"5"}
                    </p>
                    <p class="text-sm font-medium">"Workspace"</p>
                    <p class="text-muted-foreground text-sm">"Name your workspace"</p>
                </StepperContent>
                <StepperContent value=3>
                    <p class="text-muted-foreground text-xs">
                        "Step "
                        {"3"}
                        {" of "}
                        {"5"}
                    </p>
                    <p class="text-sm font-medium">"Team"</p>
                    <p class="text-muted-foreground text-sm">"Invite your teammates"</p>
                </StepperContent>
                <StepperContent value=4>
                    <p class="text-muted-foreground text-xs">
                        "Step "
                        {"4"}
                        {" of "}
                        {"5"}
                    </p>
                    <p class="text-sm font-medium">"Billing"</p>
                    <p class="text-muted-foreground text-sm">"Choose a plan"</p>
                </StepperContent>
                <StepperContent value=5>
                    <p class="text-muted-foreground text-xs">
                        "Step "
                        {"5"}
                        {" of "}
                        {"5"}
                    </p>
                    <p class="text-sm font-medium">"Review"</p>
                    <p class="text-muted-foreground text-sm">"Confirm and launch"</p>
                </StepperContent>
                <StepperContent value=6>
                    <p class="text-muted-foreground text-xs">
                        "All "
                        {"5"}
                        {" steps done"}
                    </p>
                    <p class="text-sm font-medium">"Workspace ready"</p>
                    <p class="text-muted-foreground text-sm">
                        "Setup is complete and your team can sign in."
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
