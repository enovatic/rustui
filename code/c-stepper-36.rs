use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CStepper36() -> impl IntoView {
    let current = RwSignal::new(3);
    let prev_ref = NodeRef::<leptos::html::Button>::new();
    let next_ref = NodeRef::<leptos::html::Button>::new();
    view! {
        <Stepper value=current on_value_change=move |next| current.set(next) indicators=StepIndicators::default().completed(|| view! {
                <span class=cn!("flex size-7 items-center justify-center rounded-full", "bg-blue-500 text-white")>
                    <Icon icon=lucide::ANCHOR_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                </span>
            }).active(|| view! {
                <span class=cn!("flex size-7 items-center justify-center rounded-full", "bg-blue-500 text-white")>
                    <Icon icon=lucide::ANCHOR_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                </span>
            }).inactive(|| view! {
                <span class=cn!("flex size-7 items-center justify-center rounded-full", "bg-input text-foreground")>
                    <Icon icon=lucide::ANCHOR_ICON decorative=false class="size-3.5" attr:aria-hidden="true" />
                </span>
            }) class="@container flex w-full max-w-250 flex-col gap-6" attr:aria-label="Shipment route">
            <StepperNav>
                <StepperItem step=1 class="min-w-0 items-stretch justify-start group-data-[orientation=horizontal]/stepper-nav:flex-col">
                    <div class="-mb-2.5 hidden flex-col items-center gap-1 ps-8.5 whitespace-nowrap @3xl:flex">
                        <p class="text-sm font-medium">"Maersk Sealand"</p>
                        <p class="flex items-center gap-1 text-xs font-medium text-blue-500">
                            "214E"
                            <span aria-hidden="true" class="before:bg-ring/40 flex w-2.5 justify-center before:h-3 before:w-px before:rotate-45" />
                            "Tuas"
                        </p>
                    </div>
                    <div class="flex h-8.5 items-center">
                        <StepperTrigger attr:aria-label="Singapore">
                            <StepperIndicator class="border-input/50 size-8.5 border bg-transparent not-data-[state=inactive]:border-blue-500 data-[state=active]:bg-transparent data-[state=completed]:bg-transparent" />
                        </StepperTrigger>
                        <StepperSeparator class=Signal::derive(move || cn!("bg-ring/20 m-0 data-[state=completed]:bg-blue-500", if current.get() == 1 { "bg-transparent bg-linear-to-r from-blue-500 from-75% to-ring/40 to-75% mask-[url('data:image/svg+xml,%3Csvg%20xmlns=%22http://www.w3.org/2000/svg%22%20viewBox=%220,0,13,8%22%3E%3Cpath%20d=%22M0,4Q3.25,-2.5,6.5,4T13,4%22%20fill=%22none%22%20stroke=%22%23000%22%20stroke-width=%221.5%22/%3E%3C/svg%3E')] mask-size-[0.8125rem_0.5rem] mask-repeat-x rounded-none! rtl:bg-linear-to-l rtl:mask-right group-data-[orientation=horizontal]/stepper-nav:h-2" } else { "" })) />
                    </div>
                    <div class="mt-2.5 flex flex-col gap-2 ps-0.5 pe-4">
                        <StepperTitle class=cn!("whitespace-nowrap", "@max-sm:not-data-[state=active]:sr-only")>
                            "SGSIN"
                        </StepperTitle>
                        <dl class="hidden flex-col gap-1 text-xs whitespace-nowrap @2xl:flex">
                            <div class=cn!("flex items-center gap-1")>
                                <dt class="text-muted-foreground shrink-0">"Loaded"</dt>
                                <dd class="flex min-w-0 flex-1 items-center justify-end gap-1 self-stretch">
                                    <span aria-hidden="true" class="bg-ring/30 mb-1 h-px min-w-1 flex-1 self-end mask-[linear-gradient(to_right,transparent_25%,#000_0_75%,transparent_0)] mask-size-[0.25rem_100%] mask-repeat-space" />
                                    <span class=cn!("truncate font-medium", "group-data-[state=inactive]/step:text-muted-foreground")>
                                        "16 May"
                                    </span>
                                </dd>
                            </div>
                            <div class=cn!("flex items-center gap-1")>
                                <dt class="text-muted-foreground shrink-0">"Departed"</dt>
                                <dd class="flex min-w-0 flex-1 items-center justify-end gap-1 self-stretch">
                                    <span aria-hidden="true" class="bg-ring/30 mb-1 h-px min-w-1 flex-1 self-end mask-[linear-gradient(to_right,transparent_25%,#000_0_75%,transparent_0)] mask-size-[0.25rem_100%] mask-repeat-space" />
                                    <span class=cn!("truncate font-medium", "group-data-[state=inactive]/step:text-muted-foreground")>
                                        "17 May"
                                    </span>
                                </dd>
                            </div>
                            <div class=cn!("flex items-center gap-1", "hidden @3xl:flex")>
                                <dt class="text-muted-foreground shrink-0">"Captain"</dt>
                                <dd class="flex min-w-0 flex-1 items-center justify-end gap-1 self-stretch">
                                    <span aria-hidden="true" class="bg-ring/30 mb-1 h-px min-w-1 flex-1 self-end mask-[linear-gradient(to_right,transparent_25%,#000_0_75%,transparent_0)] mask-size-[0.25rem_100%] mask-repeat-space" />
                                    <Badge variant=BadgeVariant::Outline radius=BadgeRadius::Full>
                                        <Avatar class="hidden size-3 @4xl:flex">
                                            <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="" />
                                            <AvatarFallback>"M"</AvatarFallback>
                                        </Avatar>
                                        "M. Walberg"
                                    </Badge>
                                </dd>
                            </div>
                            <div class=cn!("flex items-center gap-1", "hidden @3xl:flex")>
                                <dt class="text-muted-foreground shrink-0">"B/L"</dt>
                                <dd class="flex min-w-0 flex-1 items-center justify-end gap-1 self-stretch">
                                    <span aria-hidden="true" class="bg-ring/30 mb-1 h-px min-w-1 flex-1 self-end mask-[linear-gradient(to_right,transparent_25%,#000_0_75%,transparent_0)] mask-size-[0.25rem_100%] mask-repeat-space" />
                                    <span class=cn!("truncate font-medium", "group-data-[state=inactive]/step:text-muted-foreground")>
                                        "MSK8842A"
                                    </span>
                                </dd>
                            </div>
                        </dl>
                    </div>
                </StepperItem>
                <StepperItem step=2 class="min-w-0 items-stretch justify-start group-data-[orientation=horizontal]/stepper-nav:flex-col">
                    <div class="-mb-2.5 hidden flex-col items-center gap-1 ps-8.5 whitespace-nowrap @3xl:flex">
                        <p class="text-sm font-medium">"MSC Aurora"</p>
                        <p class="flex items-center gap-1 text-xs font-medium text-blue-500">
                            "088W"
                            <span aria-hidden="true" class="before:bg-ring/40 flex w-2.5 justify-center before:h-3 before:w-px before:rotate-45" />
                            "SAGT"
                        </p>
                    </div>
                    <div class="flex h-8.5 items-center">
                        <StepperTrigger attr:aria-label="Colombo">
                            <StepperIndicator class="border-input/50 size-8.5 border bg-transparent not-data-[state=inactive]:border-blue-500 data-[state=active]:bg-transparent data-[state=completed]:bg-transparent" />
                        </StepperTrigger>
                        <StepperSeparator class=Signal::derive(move || cn!("bg-ring/20 m-0 data-[state=completed]:bg-blue-500", if current.get() == 2 { "bg-transparent bg-linear-to-r from-blue-500 from-75% to-ring/40 to-75% mask-[url('data:image/svg+xml,%3Csvg%20xmlns=%22http://www.w3.org/2000/svg%22%20viewBox=%220,0,13,8%22%3E%3Cpath%20d=%22M0,4Q3.25,-2.5,6.5,4T13,4%22%20fill=%22none%22%20stroke=%22%23000%22%20stroke-width=%221.5%22/%3E%3C/svg%3E')] mask-size-[0.8125rem_0.5rem] mask-repeat-x rounded-none! rtl:bg-linear-to-l rtl:mask-right group-data-[orientation=horizontal]/stepper-nav:h-2" } else { "" })) />
                    </div>
                    <div class="mt-2.5 flex flex-col gap-2 ps-0.5 pe-4">
                        <StepperTitle class=cn!("whitespace-nowrap", "@max-sm:not-data-[state=active]:sr-only")>
                            "LKCMB"
                        </StepperTitle>
                        <dl class="hidden flex-col gap-1 text-xs whitespace-nowrap @2xl:flex">
                            <div class=cn!("flex items-center gap-1")>
                                <dt class="text-muted-foreground shrink-0">"Arrived"</dt>
                                <dd class="flex min-w-0 flex-1 items-center justify-end gap-1 self-stretch">
                                    <span aria-hidden="true" class="bg-ring/30 mb-1 h-px min-w-1 flex-1 self-end mask-[linear-gradient(to_right,transparent_25%,#000_0_75%,transparent_0)] mask-size-[0.25rem_100%] mask-repeat-space" />
                                    <span class=cn!("truncate font-medium", "group-data-[state=inactive]/step:text-muted-foreground")>
                                        "21 May"
                                    </span>
                                </dd>
                            </div>
                            <div class=cn!("flex items-center gap-1")>
                                <dt class="text-muted-foreground shrink-0">"Departed"</dt>
                                <dd class="flex min-w-0 flex-1 items-center justify-end gap-1 self-stretch">
                                    <span aria-hidden="true" class="bg-ring/30 mb-1 h-px min-w-1 flex-1 self-end mask-[linear-gradient(to_right,transparent_25%,#000_0_75%,transparent_0)] mask-size-[0.25rem_100%] mask-repeat-space" />
                                    <span class=cn!("truncate font-medium", "group-data-[state=inactive]/step:text-muted-foreground")>
                                        "22 May"
                                    </span>
                                </dd>
                            </div>
                            <div class=cn!("flex items-center gap-1", "hidden @3xl:flex")>
                                <dt class="text-muted-foreground shrink-0">"Containers"</dt>
                                <dd class="flex min-w-0 flex-1 items-center justify-end gap-1 self-stretch">
                                    <span aria-hidden="true" class="bg-ring/30 mb-1 h-px min-w-1 flex-1 self-end mask-[linear-gradient(to_right,transparent_25%,#000_0_75%,transparent_0)] mask-size-[0.25rem_100%] mask-repeat-space" />
                                    <span class=cn!("truncate font-medium", "group-data-[state=inactive]/step:text-warning/60 text-yellow-600")>
                                        "4×40HC"
                                    </span>
                                </dd>
                            </div>
                            <div class=cn!("flex items-center gap-1", "hidden @3xl:flex")>
                                <dt class="text-muted-foreground shrink-0">"Transship"</dt>
                                <dd class="flex min-w-0 flex-1 items-center justify-end gap-1 self-stretch">
                                    <span aria-hidden="true" class="bg-ring/30 mb-1 h-px min-w-1 flex-1 self-end mask-[linear-gradient(to_right,transparent_25%,#000_0_75%,transparent_0)] mask-size-[0.25rem_100%] mask-repeat-space" />
                                    <Badge variant=BadgeVariant::SuccessLight radius=BadgeRadius::Full>
                                        "Done"
                                    </Badge>
                                </dd>
                            </div>
                        </dl>
                    </div>
                </StepperItem>
                <StepperItem step=3 class="min-w-0 items-stretch justify-start group-data-[orientation=horizontal]/stepper-nav:flex-col">
                    <div class="-mb-2.5 hidden flex-col items-center gap-1 ps-8.5 whitespace-nowrap @3xl:flex">
                        <p class="text-sm font-medium">"MSC Aurora"</p>
                        <p class="flex items-center gap-1 text-xs font-medium text-blue-500">
                            "088W"
                            <span aria-hidden="true" class="before:bg-ring/40 flex w-2.5 justify-center before:h-3 before:w-px before:rotate-45" />
                            "Med Sea"
                        </p>
                    </div>
                    <div class="flex h-8.5 items-center">
                        <StepperTrigger attr:aria-label="Port Said">
                            <StepperIndicator class="border-input/50 size-8.5 border bg-transparent not-data-[state=inactive]:border-blue-500 data-[state=active]:bg-transparent data-[state=completed]:bg-transparent" />
                        </StepperTrigger>
                        <StepperSeparator class=Signal::derive(move || cn!("bg-ring/20 m-0 data-[state=completed]:bg-blue-500", if current.get() == 3 { "bg-transparent bg-linear-to-r from-blue-500 from-75% to-ring/40 to-75% mask-[url('data:image/svg+xml,%3Csvg%20xmlns=%22http://www.w3.org/2000/svg%22%20viewBox=%220,0,13,8%22%3E%3Cpath%20d=%22M0,4Q3.25,-2.5,6.5,4T13,4%22%20fill=%22none%22%20stroke=%22%23000%22%20stroke-width=%221.5%22/%3E%3C/svg%3E')] mask-size-[0.8125rem_0.5rem] mask-repeat-x rounded-none! rtl:bg-linear-to-l rtl:mask-right group-data-[orientation=horizontal]/stepper-nav:h-2" } else { "" })) />
                    </div>
                    <div class="mt-2.5 flex flex-col gap-2 ps-0.5 pe-4">
                        <StepperTitle class=cn!("whitespace-nowrap", "@max-sm:not-data-[state=active]:sr-only")>
                            "EGPSD"
                        </StepperTitle>
                        <dl class="hidden flex-col gap-1 text-xs whitespace-nowrap @2xl:flex">
                            <div class=cn!("flex items-center gap-1")>
                                <dt class="text-muted-foreground shrink-0">"Passed"</dt>
                                <dd class="flex min-w-0 flex-1 items-center justify-end gap-1 self-stretch">
                                    <span aria-hidden="true" class="bg-ring/30 mb-1 h-px min-w-1 flex-1 self-end mask-[linear-gradient(to_right,transparent_25%,#000_0_75%,transparent_0)] mask-size-[0.25rem_100%] mask-repeat-space" />
                                    <span class=cn!("truncate font-medium", "group-data-[state=inactive]/step:text-muted-foreground")>
                                        "26 May"
                                    </span>
                                </dd>
                            </div>
                            <div class=cn!("flex items-center gap-1")>
                                <dt class="text-muted-foreground shrink-0">"Speed"</dt>
                                <dd class="flex min-w-0 flex-1 items-center justify-end gap-1 self-stretch">
                                    <span aria-hidden="true" class="bg-ring/30 mb-1 h-px min-w-1 flex-1 self-end mask-[linear-gradient(to_right,transparent_25%,#000_0_75%,transparent_0)] mask-size-[0.25rem_100%] mask-repeat-space" />
                                    <span class=cn!("truncate font-medium", "group-data-[state=inactive]/step:text-muted-foreground")>
                                        "18kn"
                                    </span>
                                </dd>
                            </div>
                            <div class=cn!("flex items-center gap-1", "hidden @3xl:flex")>
                                <dt class="text-muted-foreground shrink-0">"Delay"</dt>
                                <dd class="flex min-w-0 flex-1 items-center justify-end gap-1 self-stretch">
                                    <span aria-hidden="true" class="bg-ring/30 mb-1 h-px min-w-1 flex-1 self-end mask-[linear-gradient(to_right,transparent_25%,#000_0_75%,transparent_0)] mask-size-[0.25rem_100%] mask-repeat-space" />
                                    <Badge variant=BadgeVariant::WarningLight radius=BadgeRadius::Full>
                                        "+1 day"
                                    </Badge>
                                </dd>
                            </div>
                            <div class=cn!("flex items-center gap-1", "hidden @3xl:flex")>
                                <dt class="text-muted-foreground shrink-0">
                                    "To"
                                    {" "}
                                    <span class="text-foreground font-medium">"NLRTM"</span>
                                </dt>
                                <dd class="flex min-w-0 flex-1 items-center justify-end gap-1 self-stretch">
                                    <span role="progressbar" aria-label="Progress to Rotterdam" aria-valuemin="0" aria-valuemax="6" aria-valuenow="4" class="flex origin-top-right -skew-x-20 gap-0.5 rtl:origin-top-left rtl:skew-x-20">
                                        <span class=cn!("h-2 w-2.5 rounded-xs border", "border-success/60 bg-success/50") />
                                        <span class=cn!("h-2 w-2.5 rounded-xs border", "border-success/60 bg-success/50") />
                                        <span class=cn!("h-2 w-2.5 rounded-xs border", "border-success/60 bg-success/50") />
                                        <span class=cn!("h-2 w-2.5 rounded-xs border", "border-success/60 bg-success/50") />
                                        <span class=cn!("h-2 w-2.5 rounded-xs border", "border-ring/60 bg-ring/20") />
                                        <span class=cn!("h-2 w-2.5 rounded-xs border", "border-ring/60 bg-ring/20") />
                                    </span>
                                </dd>
                            </div>
                        </dl>
                    </div>
                </StepperItem>
                <StepperItem step=4 class="min-w-0 items-stretch justify-start group-data-[orientation=horizontal]/stepper-nav:flex-col">
                    <div class="-mb-2.5 hidden flex-col items-center gap-1 ps-8.5 whitespace-nowrap @3xl:flex">
                        <p class="text-sm font-medium">"MSC Aurora"</p>
                        <p class="flex items-center gap-1 text-xs font-medium text-blue-500">
                            "088W"
                            <span aria-hidden="true" class="before:bg-ring/40 flex w-2.5 justify-center before:h-3 before:w-px before:rotate-45" />
                            "ECT Delta"
                        </p>
                    </div>
                    <div class="flex h-8.5 items-center">
                        <StepperTrigger attr:aria-label="Rotterdam">
                            <StepperIndicator class="border-input/50 size-8.5 border bg-transparent not-data-[state=inactive]:border-blue-500 data-[state=active]:bg-transparent data-[state=completed]:bg-transparent" />
                        </StepperTrigger>
                        <StepperSeparator class=Signal::derive(move || cn!("bg-ring/20 m-0 data-[state=completed]:bg-blue-500", if current.get() == 4 { "bg-transparent bg-linear-to-r from-blue-500 from-75% to-ring/40 to-75% mask-[url('data:image/svg+xml,%3Csvg%20xmlns=%22http://www.w3.org/2000/svg%22%20viewBox=%220,0,13,8%22%3E%3Cpath%20d=%22M0,4Q3.25,-2.5,6.5,4T13,4%22%20fill=%22none%22%20stroke=%22%23000%22%20stroke-width=%221.5%22/%3E%3C/svg%3E')] mask-size-[0.8125rem_0.5rem] mask-repeat-x rounded-none! rtl:bg-linear-to-l rtl:mask-right group-data-[orientation=horizontal]/stepper-nav:h-2" } else { "" })) />
                    </div>
                    <div class="mt-2.5 flex flex-col gap-2 ps-0.5 pe-4">
                        <StepperTitle class=cn!("whitespace-nowrap", "@max-sm:not-data-[state=active]:sr-only")>
                            "NLRTM"
                        </StepperTitle>
                        <dl class="hidden flex-col gap-1 text-xs whitespace-nowrap @2xl:flex">
                            <div class=cn!("flex items-center gap-1")>
                                <dt class="text-muted-foreground shrink-0">"ETA"</dt>
                                <dd class="flex min-w-0 flex-1 items-center justify-end gap-1 self-stretch">
                                    <span aria-hidden="true" class="bg-ring/30 mb-1 h-px min-w-1 flex-1 self-end mask-[linear-gradient(to_right,transparent_25%,#000_0_75%,transparent_0)] mask-size-[0.25rem_100%] mask-repeat-space" />
                                    <span class=cn!("truncate font-medium", "group-data-[state=inactive]/step:text-muted-foreground")>
                                        "03 Jun"
                                    </span>
                                </dd>
                            </div>
                            <div class=cn!("flex items-center gap-1")>
                                <dt class="text-muted-foreground shrink-0">"ETD"</dt>
                                <dd class="flex min-w-0 flex-1 items-center justify-end gap-1 self-stretch">
                                    <span aria-hidden="true" class="bg-ring/30 mb-1 h-px min-w-1 flex-1 self-end mask-[linear-gradient(to_right,transparent_25%,#000_0_75%,transparent_0)] mask-size-[0.25rem_100%] mask-repeat-space" />
                                    <span class=cn!("truncate font-medium", "group-data-[state=inactive]/step:text-muted-foreground")>
                                        "04 Jun"
                                    </span>
                                </dd>
                            </div>
                            <div class=cn!("flex items-center gap-1", "hidden @3xl:flex")>
                                <dt class="text-muted-foreground shrink-0">"Unload"</dt>
                                <dd class="flex min-w-0 flex-1 items-center justify-end gap-1 self-stretch">
                                    <span aria-hidden="true" class="bg-ring/30 mb-1 h-px min-w-1 flex-1 self-end mask-[linear-gradient(to_right,transparent_25%,#000_0_75%,transparent_0)] mask-size-[0.25rem_100%] mask-repeat-space" />
                                    <span class=cn!("truncate font-medium", "group-data-[state=inactive]/step:text-warning/60 text-yellow-600")>
                                        "1×40HC"
                                    </span>
                                </dd>
                            </div>
                            <div class=cn!("flex items-center gap-1", "hidden @3xl:flex")>
                                <dt class="text-muted-foreground shrink-0">"Customs"</dt>
                                <dd class="flex min-w-0 flex-1 items-center justify-end gap-1 self-stretch">
                                    <span aria-hidden="true" class="bg-ring/30 mb-1 h-px min-w-1 flex-1 self-end mask-[linear-gradient(to_right,transparent_25%,#000_0_75%,transparent_0)] mask-size-[0.25rem_100%] mask-repeat-space" />
                                    <Badge variant=BadgeVariant::Secondary radius=BadgeRadius::Full>
                                        "Pending"
                                    </Badge>
                                </dd>
                            </div>
                        </dl>
                    </div>
                </StepperItem>
                <StepperItem step=5 class="min-w-0 items-stretch justify-start group-data-[orientation=horizontal]/stepper-nav:flex-col">
                    <div class="-mb-2.5 hidden flex-col items-center gap-1 ps-8.5 whitespace-nowrap @3xl:flex">
                        <p class="text-sm font-medium">"DB Cargo"</p>
                        <p class="flex items-center gap-1 text-xs font-medium text-blue-500">
                            "4410"
                            <span aria-hidden="true" class="before:bg-ring/40 flex w-2.5 justify-center before:h-3 before:w-px before:rotate-45" />
                            "CTA"
                        </p>
                    </div>
                    <div class="flex h-8.5 items-center">
                        <StepperTrigger tabindex=Signal::derive(move || if current.get() > 5 { Some(0) } else { None }) attr:aria-label="Hamburg">
                            <StepperIndicator class="border-input/50 size-8.5 border bg-transparent not-data-[state=inactive]:border-blue-500 data-[state=active]:bg-transparent data-[state=completed]:bg-transparent" />
                        </StepperTrigger>
                        <StepperSeparator class=Signal::derive(move || cn!("bg-ring/20 m-0 data-[state=completed]:bg-blue-500", if current.get() == 5 { "bg-transparent bg-linear-to-r from-blue-500 from-75% to-ring/40 to-75% mask-[url('data:image/svg+xml,%3Csvg%20xmlns=%22http://www.w3.org/2000/svg%22%20viewBox=%220,0,13,8%22%3E%3Cpath%20d=%22M0,4Q3.25,-2.5,6.5,4T13,4%22%20fill=%22none%22%20stroke=%22%23000%22%20stroke-width=%221.5%22/%3E%3C/svg%3E')] mask-size-[0.8125rem_0.5rem] mask-repeat-x rounded-none! rtl:bg-linear-to-l rtl:mask-right group-data-[orientation=horizontal]/stepper-nav:h-2" } else { "" })) />
                    </div>
                    <div class="mt-2.5 flex flex-col gap-2 ps-0.5 pe-4">
                        <StepperTitle class=Signal::derive(move || cn!("whitespace-nowrap", if !(current.get() > 5) { "@max-sm:not-data-[state=active]:sr-only" } else { "" }))>
                            "DEHAM"
                        </StepperTitle>
                        <dl class="hidden flex-col gap-1 text-xs whitespace-nowrap @2xl:flex">
                            <div class=cn!("flex items-center gap-1")>
                                <dt class="text-muted-foreground shrink-0">"ETA"</dt>
                                <dd class="flex min-w-0 flex-1 items-center justify-end gap-1 self-stretch">
                                    <span aria-hidden="true" class="bg-ring/30 mb-1 h-px min-w-1 flex-1 self-end mask-[linear-gradient(to_right,transparent_25%,#000_0_75%,transparent_0)] mask-size-[0.25rem_100%] mask-repeat-space" />
                                    <span class=cn!("truncate font-medium", "group-data-[state=inactive]/step:text-muted-foreground")>
                                        "06 Jun"
                                    </span>
                                </dd>
                            </div>
                            <div class=cn!("flex items-center gap-1")>
                                <dt class="text-muted-foreground shrink-0">"ETD"</dt>
                                <dd class="flex min-w-0 flex-1 items-center justify-end gap-1 self-stretch">
                                    <span aria-hidden="true" class="bg-ring/30 mb-1 h-px min-w-1 flex-1 self-end mask-[linear-gradient(to_right,transparent_25%,#000_0_75%,transparent_0)] mask-size-[0.25rem_100%] mask-repeat-space" />
                                    <span class=cn!("truncate font-medium", "group-data-[state=inactive]/step:text-muted-foreground")>
                                        "07 Jun"
                                    </span>
                                </dd>
                            </div>
                            <div class=cn!("flex items-center gap-1", "hidden @3xl:flex")>
                                <dt class="text-muted-foreground shrink-0">"Unload"</dt>
                                <dd class="flex min-w-0 flex-1 items-center justify-end gap-1 self-stretch">
                                    <span aria-hidden="true" class="bg-ring/30 mb-1 h-px min-w-1 flex-1 self-end mask-[linear-gradient(to_right,transparent_25%,#000_0_75%,transparent_0)] mask-size-[0.25rem_100%] mask-repeat-space" />
                                    <span class=cn!("truncate font-medium", "group-data-[state=inactive]/step:text-warning/60 text-yellow-600")>
                                        "3×40HC"
                                    </span>
                                </dd>
                            </div>
                            <div class=cn!("flex items-center gap-1", "hidden @3xl:flex")>
                                <dt class="text-muted-foreground shrink-0">"Onward"</dt>
                                <dd class="flex min-w-0 flex-1 items-center justify-end gap-1 self-stretch">
                                    <span aria-hidden="true" class="bg-ring/30 mb-1 h-px min-w-1 flex-1 self-end mask-[linear-gradient(to_right,transparent_25%,#000_0_75%,transparent_0)] mask-size-[0.25rem_100%] mask-repeat-space" />
                                    <Badge variant=BadgeVariant::Secondary radius=BadgeRadius::Full>
                                        "Rail"
                                    </Badge>
                                </dd>
                            </div>
                        </dl>
                    </div>
                </StepperItem>
                <IconTile radius=IconTileRadius::Full size=IconTileSize::Sm attr:aria-hidden="true" class="[--icon-tile-size:--spacing(8.5)] @3xl:mt-7.5">
                    <Icon icon=lucide::ARROW_RIGHT_ICON class="text-muted-foreground size-3.5 rtl:rotate-180" />
                </IconTile>
            </StepperNav>
            <StepperPanel class="text-center">
                <StepperContent value=1>
                    <p class="text-sm font-medium">"Singapore"</p>
                    <p class="text-muted-foreground text-sm">
                        "Loaded at Tuas onto Maersk Sealand, voyage 214E, and sailed on 17 May."
                    </p>
                </StepperContent>
                <StepperContent value=2>
                    <p class="text-sm font-medium">"Colombo"</p>
                    <p class="text-muted-foreground text-sm">
                        "All 4 containers moved to MSC Aurora at SAGT and sailed on 22 May."
                    </p>
                </StepperContent>
                <StepperContent value=3>
                    <p class="text-sm font-medium">"Port Said"</p>
                    <p class="text-muted-foreground text-sm">
                        "Through the Suez Canal on 26 May at 18 knots, now a day behind."
                    </p>
                </StepperContent>
                <StepperContent value=4>
                    <p class="text-sm font-medium">"Rotterdam"</p>
                    <p class="text-muted-foreground text-sm">
                        "Due at ECT Delta on 3 June to unload 1 container once customs clear it."
                    </p>
                </StepperContent>
                <StepperContent value=5>
                    <p class="text-sm font-medium">"Hamburg"</p>
                    <p class="text-muted-foreground text-sm">
                        "Due on 6 June, then the last 3 containers go on by DB Cargo train 4410."
                    </p>
                </StepperContent>
                <StepperContent value=6>
                    <p class="text-sm font-medium">"Arrived in Hamburg"</p>
                    <p class="text-muted-foreground text-sm">
                        "Discharged at the terminal, the voyage is complete."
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
