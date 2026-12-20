use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CStepper16() -> impl IntoView {
    let current = RwSignal::new(3);
    let prev_ref = NodeRef::<leptos::html::Button>::new();
    let next_ref = NodeRef::<leptos::html::Button>::new();
    view! {
        <div class="@container mx-auto w-full max-w-lg">
            <Stepper value=current on_value_change=move |next| current.set(next) orientation=Orientation::Vertical indicators=StepIndicators::default().completed(|| view! {
                    <span class="bg-success flex size-2.5 items-center justify-center rounded-full text-white">
                        <Icon icon=lucide::CHECK_ICON decorative=false class="size-2" attr:aria-hidden="true" />
                    </span>
                }).inactive(|| view! {
                    <span class="bg-ring/80 flex size-2.5 items-center justify-center rounded-full text-white">
                        <Icon icon=lucide::CIRCLE_DASHED_ICON decorative=false class="size-2" attr:aria-hidden="true" />
                    </span>
                }).loading(|| view! {
                    <span class="relative flex size-3.5 items-center justify-center">
                        <svg viewBox="0 0 14 14" fill="none" stroke-width="1" aria-hidden="true" class="absolute inset-0 size-full" inner_html={r##"<circle cx="7" cy="7" r="6" pathLength="44" stroke-dasharray="3 1" class="stroke-ring/50" /><circle cx="7" cy="7" r="6" pathLength="44" stroke-width="2" stroke-linecap="round" stroke-dasharray="15 29" class="stroke-success origin-center motion-safe:animate-spin" />"##} />
                        <span class="bg-ring/80 size-2 rounded-full" />
                    </span>
                }) class="flex flex-col gap-6 @md:flex-row @md:items-start" attr:aria-label="Delivery route">
                <StepperNav class="w-full max-w-60 shrink-0 gap-2.5">
                    <StepperItem step=1 loading=true class="relative min-h-5 justify-start gap-1.5 group-data-[orientation=vertical]/stepper-nav:flex-row">
                        <StepperTrigger class="relative gap-1.5 after:absolute after:inset-x-0 after:-inset-y-1.25">
                            <StepperIndicator class="border-ring/80 data-[state=completed]:border-success size-3.5 border bg-transparent data-[state=active]:border-0 data-[state=active]:bg-transparent data-[state=completed]:bg-transparent" />
                            <StepperTitle>"Damrak 12"</StepperTitle>
                            <span class="sr-only">
                                ", "
                                {move || if 1 < current.get() { "Arrived at 09:12" } else if current.get() == 1 { "On time" } else { "Expected at 09:12" }}
                            </span>
                        </StepperTrigger>
                        {move || if current.get() == 1 { view! {
                                    <Badge variant=BadgeVariant::SuccessLight radius=BadgeRadius::Full attr:aria-hidden="true">
                                        {move || if 1 < current.get() { "Arrived at 09:12" } else if current.get() == 1 { "On time" } else { "Expected at 09:12" }}
                                    </Badge>
                            }.into_any() } else { view! {
                                    <Tooltip>
                                        <TooltipTrigger attr:tabindex="-1" attr:aria-hidden="true" class="flex">
                                            <Icon icon=lucide::INFO_ICON decorative=false class="text-muted-foreground hover:text-foreground size-3.5" attr:aria-hidden="true" />
                                        </TooltipTrigger>
                                        <TooltipContent>
                                            {move || if 1 < current.get() { "Arrived at 09:12" } else if current.get() == 1 { "On time" } else { "Expected at 09:12" }}
                                        </TooltipContent>
                                    </Tooltip>
                        }.into_any() }}
                        <StepperSeparator class=Signal::derive(move || cn!("from-ring/80 to-ring/80 data-[state=completed]:from-success pointer-events-none absolute start-1.75 top-4.5 m-0 -translate-x-1/2 bg-transparent bg-linear-to-b to-70% mask-[radial-gradient(circle_closest-side,#000_90%,transparent)] mask-size-[0.1875rem_0.3125rem] mask-center group-data-[orientation=vertical]/stepper-nav:h-3.5 group-data-[orientation=vertical]/stepper-nav:w-0.75 rtl:translate-x-1/2", if 2 < current.get() { "to-success" } else { "data-[state=completed]:to-ring" })) />
                    </StepperItem>
                    <StepperItem step=2 loading=true class="relative min-h-5 justify-start gap-1.5 group-data-[orientation=vertical]/stepper-nav:flex-row">
                        <StepperTrigger class="relative gap-1.5 after:absolute after:inset-x-0 after:-inset-y-1.25">
                            <StepperIndicator class="border-ring/80 data-[state=completed]:border-success size-3.5 border bg-transparent data-[state=active]:border-0 data-[state=active]:bg-transparent data-[state=completed]:bg-transparent" />
                            <StepperTitle>"Rokin 75"</StepperTitle>
                            <span class="sr-only">
                                ", "
                                {move || if 2 < current.get() { "Arrived at 09:31" } else if current.get() == 2 { "On time" } else { "Expected at 09:31" }}
                            </span>
                        </StepperTrigger>
                        {move || if current.get() == 2 { view! {
                                    <Badge variant=BadgeVariant::SuccessLight radius=BadgeRadius::Full attr:aria-hidden="true">
                                        {move || if 2 < current.get() { "Arrived at 09:31" } else if current.get() == 2 { "On time" } else { "Expected at 09:31" }}
                                    </Badge>
                            }.into_any() } else { view! {
                                    <Tooltip>
                                        <TooltipTrigger attr:tabindex="-1" attr:aria-hidden="true" class="flex">
                                            <Icon icon=lucide::INFO_ICON decorative=false class="text-muted-foreground hover:text-foreground size-3.5" attr:aria-hidden="true" />
                                        </TooltipTrigger>
                                        <TooltipContent>
                                            {move || if 2 < current.get() { "Arrived at 09:31" } else if current.get() == 2 { "On time" } else { "Expected at 09:31" }}
                                        </TooltipContent>
                                    </Tooltip>
                        }.into_any() }}
                        <StepperSeparator class=Signal::derive(move || cn!("from-ring/80 to-ring/80 data-[state=completed]:from-success pointer-events-none absolute start-1.75 top-4.5 m-0 -translate-x-1/2 bg-transparent bg-linear-to-b to-70% mask-[radial-gradient(circle_closest-side,#000_90%,transparent)] mask-size-[0.1875rem_0.3125rem] mask-center group-data-[orientation=vertical]/stepper-nav:h-3.5 group-data-[orientation=vertical]/stepper-nav:w-0.75 rtl:translate-x-1/2", if 3 < current.get() { "to-success" } else { "data-[state=completed]:to-ring" })) />
                    </StepperItem>
                    <StepperItem step=3 loading=true class="relative min-h-5 justify-start gap-1.5 group-data-[orientation=vertical]/stepper-nav:flex-row">
                        <StepperTrigger class="relative gap-1.5 after:absolute after:inset-x-0 after:-inset-y-1.25">
                            <StepperIndicator class="border-ring/80 data-[state=completed]:border-success size-3.5 border bg-transparent data-[state=active]:border-0 data-[state=active]:bg-transparent data-[state=completed]:bg-transparent" />
                            <StepperTitle>"Nieuwezijds 112"</StepperTitle>
                            <span class="sr-only">
                                ", "
                                {move || if 3 < current.get() { "Arrived at 09:48" } else if current.get() == 3 { "On time" } else { "Expected at 09:48" }}
                            </span>
                        </StepperTrigger>
                        {move || if current.get() == 3 { view! {
                                    <Badge variant=BadgeVariant::SuccessLight radius=BadgeRadius::Full attr:aria-hidden="true">
                                        {move || if 3 < current.get() { "Arrived at 09:48" } else if current.get() == 3 { "On time" } else { "Expected at 09:48" }}
                                    </Badge>
                            }.into_any() } else { view! {
                                    <Tooltip>
                                        <TooltipTrigger attr:tabindex="-1" attr:aria-hidden="true" class="flex">
                                            <Icon icon=lucide::INFO_ICON decorative=false class="text-muted-foreground hover:text-foreground size-3.5" attr:aria-hidden="true" />
                                        </TooltipTrigger>
                                        <TooltipContent>
                                            {move || if 3 < current.get() { "Arrived at 09:48" } else if current.get() == 3 { "On time" } else { "Expected at 09:48" }}
                                        </TooltipContent>
                                    </Tooltip>
                        }.into_any() }}
                        <StepperSeparator class=Signal::derive(move || cn!("from-ring/80 to-ring/80 data-[state=completed]:from-success pointer-events-none absolute start-1.75 top-4.5 m-0 -translate-x-1/2 bg-transparent bg-linear-to-b to-70% mask-[radial-gradient(circle_closest-side,#000_90%,transparent)] mask-size-[0.1875rem_0.3125rem] mask-center group-data-[orientation=vertical]/stepper-nav:h-3.5 group-data-[orientation=vertical]/stepper-nav:w-0.75 rtl:translate-x-1/2", if 4 < current.get() { "to-success" } else { "data-[state=completed]:to-ring" })) />
                    </StepperItem>
                    <StepperItem step=4 loading=true class="relative min-h-5 justify-start gap-1.5 group-data-[orientation=vertical]/stepper-nav:flex-row">
                        <StepperTrigger class="relative gap-1.5 after:absolute after:inset-x-0 after:-inset-y-1.25">
                            <StepperIndicator class="border-ring/80 data-[state=completed]:border-success size-3.5 border bg-transparent data-[state=active]:border-0 data-[state=active]:bg-transparent data-[state=completed]:bg-transparent" />
                            <StepperTitle>"Spuistraat 210"</StepperTitle>
                            <span class="sr-only">
                                ", "
                                {move || if 4 < current.get() { "Arrived at 10:05" } else if current.get() == 4 { "On time" } else { "Expected at 10:05" }}
                            </span>
                        </StepperTrigger>
                        {move || if current.get() == 4 { view! {
                                    <Badge variant=BadgeVariant::SuccessLight radius=BadgeRadius::Full attr:aria-hidden="true">
                                        {move || if 4 < current.get() { "Arrived at 10:05" } else if current.get() == 4 { "On time" } else { "Expected at 10:05" }}
                                    </Badge>
                            }.into_any() } else { view! {
                                    <Tooltip>
                                        <TooltipTrigger attr:tabindex="-1" attr:aria-hidden="true" class="flex">
                                            <Icon icon=lucide::INFO_ICON decorative=false class="text-muted-foreground hover:text-foreground size-3.5" attr:aria-hidden="true" />
                                        </TooltipTrigger>
                                        <TooltipContent>
                                            {move || if 4 < current.get() { "Arrived at 10:05" } else if current.get() == 4 { "On time" } else { "Expected at 10:05" }}
                                        </TooltipContent>
                                    </Tooltip>
                        }.into_any() }}
                        <StepperSeparator class=Signal::derive(move || cn!("from-ring/80 to-ring/80 data-[state=completed]:from-success pointer-events-none absolute start-1.75 top-4.5 m-0 -translate-x-1/2 bg-transparent bg-linear-to-b to-70% mask-[radial-gradient(circle_closest-side,#000_90%,transparent)] mask-size-[0.1875rem_0.3125rem] mask-center group-data-[orientation=vertical]/stepper-nav:h-3.5 group-data-[orientation=vertical]/stepper-nav:w-0.75 rtl:translate-x-1/2", if 5 < current.get() { "to-success" } else { "data-[state=completed]:to-ring" })) />
                    </StepperItem>
                    <StepperItem step=5 loading=true class="relative min-h-5 justify-start gap-1.5 group-data-[orientation=vertical]/stepper-nav:flex-row">
                        <StepperTrigger tabindex=Signal::derive(move || if current.get() > 5 { Some(0) } else { None }) class="relative gap-1.5 after:absolute after:inset-x-0 after:-inset-y-1.25">
                            <StepperIndicator class="border-ring/80 data-[state=completed]:border-success size-3.5 border bg-transparent data-[state=active]:border-0 data-[state=active]:bg-transparent data-[state=completed]:bg-transparent" />
                            <StepperTitle>"Haarlemmerstraat 44"</StepperTitle>
                            <span class="sr-only">
                                ", "
                                {move || if 5 < current.get() { "Arrived at 10:20" } else if current.get() == 5 { "On time" } else { "Expected at 10:20" }}
                            </span>
                        </StepperTrigger>
                        {move || if current.get() == 5 { view! {
                                    <Badge variant=BadgeVariant::SuccessLight radius=BadgeRadius::Full attr:aria-hidden="true">
                                        {move || if 5 < current.get() { "Arrived at 10:20" } else if current.get() == 5 { "On time" } else { "Expected at 10:20" }}
                                    </Badge>
                            }.into_any() } else { view! {
                                    <Tooltip>
                                        <TooltipTrigger attr:tabindex="-1" attr:aria-hidden="true" class="flex">
                                            <Icon icon=lucide::INFO_ICON decorative=false class="text-muted-foreground hover:text-foreground size-3.5" attr:aria-hidden="true" />
                                        </TooltipTrigger>
                                        <TooltipContent>
                                            {move || if 5 < current.get() { "Arrived at 10:20" } else if current.get() == 5 { "On time" } else { "Expected at 10:20" }}
                                        </TooltipContent>
                                    </Tooltip>
                        }.into_any() }}
                    </StepperItem>
                </StepperNav>
                <Separator attr:aria-hidden="true" class="@md:hidden" />
                <Separator attr:aria-hidden="true" orientation=Orientation::Vertical class="hidden @md:block" />
                <div class="flex min-w-0 flex-1 flex-col gap-3 text-start">
                    <StepperPanel>
                        <StepperContent value=1>
                            <p class="text-sm font-medium">"Damrak 12"</p>
                            <p class="text-muted-foreground text-sm">
                                "Stop "
                                {"1"}
                                {" of "}
                                {"5"}
                                {", due at "}
                                {"09:12"}
                            </p>
                        </StepperContent>
                        <StepperContent value=2>
                            <p class="text-sm font-medium">"Rokin 75"</p>
                            <p class="text-muted-foreground text-sm">
                                "Stop "
                                {"2"}
                                {" of "}
                                {"5"}
                                {", due at "}
                                {"09:31"}
                            </p>
                        </StepperContent>
                        <StepperContent value=3>
                            <p class="text-sm font-medium">"Nieuwezijds 112"</p>
                            <p class="text-muted-foreground text-sm">
                                "Stop "
                                {"3"}
                                {" of "}
                                {"5"}
                                {", due at "}
                                {"09:48"}
                            </p>
                        </StepperContent>
                        <StepperContent value=4>
                            <p class="text-sm font-medium">"Spuistraat 210"</p>
                            <p class="text-muted-foreground text-sm">
                                "Stop "
                                {"4"}
                                {" of "}
                                {"5"}
                                {", due at "}
                                {"10:05"}
                            </p>
                        </StepperContent>
                        <StepperContent value=5>
                            <p class="text-sm font-medium">"Haarlemmerstraat 44"</p>
                            <p class="text-muted-foreground text-sm">
                                "Stop "
                                {"5"}
                                {" of "}
                                {"5"}
                                {", due at "}
                                {"10:20"}
                            </p>
                        </StepperContent>
                        <StepperContent value=6>
                            <p class="text-sm font-medium">"Route complete"</p>
                            <p class="text-muted-foreground text-sm">
                                "All "
                                {"5"}
                                {" stops delivered"}
                            </p>
                        </StepperContent>
                    </StepperPanel>
                    <div class="flex justify-start gap-2">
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
                </div>
            </Stepper>
        </div>
    }
}
