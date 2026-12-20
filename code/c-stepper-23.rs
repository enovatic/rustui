use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CStepper23() -> impl IntoView {
    let current = RwSignal::new(2);
    let prev_ref = NodeRef::<leptos::html::Button>::new();
    let next_ref = NodeRef::<leptos::html::Button>::new();
    view! {
        <Stepper value=current on_value_change=move |next| current.set(next) indicators=StepIndicators::default().completed(|| view! {
                <svg viewBox="0 0 14 14" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" class="size-3.5" inner_html={r##"<circle cx="7" cy="7" r="6.3" stroke-width="1.4" /><path d="m4.33 7.15 1.67 1.54 3.67-3.38" stroke-width="1.5" />"##} />
                <span class="sr-only">"Completed"</span>
            }).inactive(|| view! {
                <svg viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.4" aria-hidden="true" class="size-3 overflow-visible" inner_html={r##"<circle cx="6" cy="6" r="6" stroke-dasharray="3 1" pathLength="36" transform="rotate(-54 6 6)" stroke-opacity="1" />"##} />
            }).loading(|| view! {
                <svg viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.4" aria-hidden="true" class="size-3 overflow-visible" inner_html={r##"<circle cx="6" cy="6" r="6" stroke-dasharray="3 1" pathLength="36" transform="rotate(-54 6 6)" stroke-opacity="0.4" /><circle cx="6" cy="6" r="6" stroke-dasharray="38.5 61.5" stroke-dashoffset="32.7" pathLength="100" class="origin-center motion-safe:animate-spin" />"##} />
                <span class="sr-only">"In progress"</span>
            }) class="@container max-w-175" attr:aria-label="Add a card">
            <Frame class="w-full" variant=FrameVariant::Ghost>
                <FramePanel>
                    <StepperNav class="-mx-(--frame-panel-px) -mt-(--frame-panel-py) flex data-[orientation=horizontal]:w-auto">
                        <StepperItem step=1 loading=true class="min-w-0 flex-1">
                            <StepperTrigger class="w-full min-w-0 rounded-none focus-visible:ring-inset">
                                <span class=cn!("flex h-7.5 min-w-0 flex-1 flex-col justify-between", "text-info")>
                                    <span aria-hidden="true" class="h-1 bg-current group-data-[state=active]/step:h-2 group-data-[state=active]/step:rounded-b-[min(var(--radius-sm)_-_2px,var(--frame-panel-radius))]" />
                                    <span class="flex items-center justify-between gap-1 px-3 whitespace-nowrap">
                                        <StepperTitle class="text-current/60 data-[state=active]:text-current">
                                            <span class="@max-md:sr-only">"Step "</span>
                                            "1"
                                        </StepperTitle>
                                        <StepperIndicator class="size-3 overflow-visible bg-transparent text-current opacity-40 data-[state=active]:bg-transparent data-[state=active]:text-current data-[state=active]:opacity-100 data-[state=completed]:size-3.5 data-[state=completed]:bg-transparent data-[state=completed]:text-current" />
                                    </span>
                                </span>
                            </StepperTrigger>
                        </StepperItem>
                        <StepperItem step=2 loading=true class="min-w-0 flex-1">
                            <StepperTrigger class="w-full min-w-0 rounded-none focus-visible:ring-inset">
                                <span class=cn!("flex h-7.5 min-w-0 flex-1 flex-col justify-between", "text-warning")>
                                    <span aria-hidden="true" class="h-1 bg-current group-data-[state=active]/step:h-2 group-data-[state=active]/step:rounded-b-[min(var(--radius-sm)_-_2px,var(--frame-panel-radius))]" />
                                    <span class="flex items-center justify-between gap-1 px-3 whitespace-nowrap">
                                        <StepperTitle class="text-current/60 data-[state=active]:text-current">
                                            <span class="@max-md:sr-only">"Step "</span>
                                            "2"
                                        </StepperTitle>
                                        <StepperIndicator class="size-3 overflow-visible bg-transparent text-current opacity-40 data-[state=active]:bg-transparent data-[state=active]:text-current data-[state=active]:opacity-100 data-[state=completed]:size-3.5 data-[state=completed]:bg-transparent data-[state=completed]:text-current" />
                                    </span>
                                </span>
                            </StepperTrigger>
                        </StepperItem>
                        <StepperItem step=3 loading=true class="min-w-0 flex-1">
                            <StepperTrigger class="w-full min-w-0 rounded-none focus-visible:ring-inset">
                                <span class=cn!("flex h-7.5 min-w-0 flex-1 flex-col justify-between", "text-blue-500")>
                                    <span aria-hidden="true" class="h-1 bg-current group-data-[state=active]/step:h-2 group-data-[state=active]/step:rounded-b-[min(var(--radius-sm)_-_2px,var(--frame-panel-radius))]" />
                                    <span class="flex items-center justify-between gap-1 px-3 whitespace-nowrap">
                                        <StepperTitle class="text-current/60 data-[state=active]:text-current">
                                            <span class="@max-md:sr-only">"Step "</span>
                                            "3"
                                        </StepperTitle>
                                        <StepperIndicator class="size-3 overflow-visible bg-transparent text-current opacity-40 data-[state=active]:bg-transparent data-[state=active]:text-current data-[state=active]:opacity-100 data-[state=completed]:size-3.5 data-[state=completed]:bg-transparent data-[state=completed]:text-current" />
                                    </span>
                                </span>
                            </StepperTrigger>
                        </StepperItem>
                        <StepperItem step=4 loading=true class="min-w-0 flex-1">
                            <StepperTrigger tabindex=Signal::derive(move || if current.get() > 4 { Some(0) } else { None }) class="w-full min-w-0 rounded-none focus-visible:ring-inset">
                                <span class=cn!("flex h-7.5 min-w-0 flex-1 flex-col justify-between", "text-success")>
                                    <span aria-hidden="true" class="h-1 bg-current group-data-[state=active]/step:h-2 group-data-[state=active]/step:rounded-b-[min(var(--radius-sm)_-_2px,var(--frame-panel-radius))]" />
                                    <span class="flex items-center justify-between gap-1 px-3 whitespace-nowrap">
                                        <StepperTitle class="text-current/60 data-[state=active]:text-current">
                                            <span class="@max-md:sr-only">"Step "</span>
                                            "4"
                                        </StepperTitle>
                                        <StepperIndicator class="size-3 overflow-visible bg-transparent text-current opacity-40 data-[state=active]:bg-transparent data-[state=active]:text-current data-[state=active]:opacity-100 data-[state=completed]:size-3.5 data-[state=completed]:bg-transparent data-[state=completed]:text-current" />
                                    </span>
                                </span>
                            </StepperTrigger>
                        </StepperItem>
                    </StepperNav>
                    <StepperPanel class="mt-6 flex flex-col items-center">
                        <svg width="200" height="130" viewBox="0 0 200 130" fill="none" aria-hidden="true" inner_html={r##"<rect x="48" y="12" width="120" height="78" rx="10" transform="rotate(6 108 51)" class="fill-muted/50 dark:fill-muted/25" /><rect x="36" y="18" width="128" height="82" rx="10" stroke-width="1.5" class="fill-background stroke-border" /><rect x="52" y="38" width="22" height="16" rx="3" class="fill-muted-foreground/15 stroke-muted-foreground/20" /><path d="M52 46H74M63 38V54" stroke-width="0.8" class="stroke-muted-foreground/15" /><path d="M84 42Q87 46 84 50M88 40Q92 46 88 52M92 38Q97 46 92 54" stroke-width="1.5" stroke-linecap="round" class="stroke-muted-foreground/20" /><circle cx="56" cy="68" r="2" class="fill-muted-foreground/20" /><circle cx="64" cy="68" r="2" class="fill-muted-foreground/20" /><circle cx="72" cy="68" r="2" class="fill-muted-foreground/20" /><circle cx="80" cy="68" r="2" class="fill-muted-foreground/20" /><circle cx="94" cy="68" r="2" class="fill-muted-foreground/15" /><circle cx="102" cy="68" r="2" class="fill-muted-foreground/15" /><circle cx="110" cy="68" r="2" class="fill-muted-foreground/15" /><circle cx="118" cy="68" r="2" class="fill-muted-foreground/15" /><rect x="52" y="80" width="40" height="3" rx="1.5" class="fill-muted-foreground/12" /><rect x="120" y="80" width="28" height="3" rx="1.5" class="fill-muted-foreground/12" /><circle cx="140" cy="88" r="6" class="fill-muted-foreground/8" /><circle cx="150" cy="88" r="6" class="fill-muted-foreground/12" /><circle cx="26" cy="50" r="3" class="fill-primary/10" /><circle cx="180" cy="40" r="2" class="fill-primary/10" /><path d="M174 70L178 66V74Z" class="fill-muted-foreground/10" />"##} />
                        <StepperContent value=1>
                            <p class="text-muted-foreground text-center text-sm">
                                "Enter the card number and expiry"
                            </p>
                        </StepperContent>
                        <StepperContent value=2>
                            <p class="text-muted-foreground text-center text-sm">"Add the billing address"</p>
                        </StepperContent>
                        <StepperContent value=3>
                            <p class="text-muted-foreground text-center text-sm">
                                "Confirm the card with your bank"
                            </p>
                        </StepperContent>
                        <StepperContent value=4>
                            <p class="text-muted-foreground text-center text-sm">
                                "Review and save the card"
                            </p>
                        </StepperContent>
                        <StepperContent value=5>
                            <p class="text-muted-foreground text-center text-sm">
                                "Card saved and ready to use"
                            </p>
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
                </FramePanel>
            </Frame>
        </Stepper>
    }
}
