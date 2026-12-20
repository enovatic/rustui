use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CStepper38() -> impl IntoView {
    let current = RwSignal::new(4);
    let prev_ref = NodeRef::<leptos::html::Button>::new();
    let next_ref = NodeRef::<leptos::html::Button>::new();
    let row_ref = NodeRef::<leptos::html::Div>::new();
    keep_tab_in_view(row_ref, current);
    view! {
        <Stepper value=current on_value_change=move |next| current.set(next) class="max-w-200" attr:aria-label="Shipment tracking">
            <div class="@container relative -mx-1 overflow-x-auto px-1 pb-1" node_ref=row_ref>
                <StepperNav class="min-w-max">
                    <StepperItem step=1 class="grid grid-cols-[auto_1fr] grid-rows-[1.25rem_auto] not-last:flex-auto">
                        {move || if current.get() == 1 { view! {
                                    <span aria-hidden="true" class=cn!("grid items-center", "grid-cols-[1fr_auto_1fr]")>
                                        <span class="bg-success h-1 group-first/step:rounded-s-full" />
                                        <Badge variant=BadgeVariant::Success class="px-0.75">
                                            <Icon icon=lucide::PLANE_ICON class="size-3.5 rotate-45 rtl:-scale-x-100 rtl:-rotate-45" />
                                        </Badge>
                                        <span class="bg-ring/40 mask-[url('data:image/svg+xml,%3Csvg%20xmlns=%22http://www.w3.org/2000/svg%22%20viewBox=%220,0,5.5,4%22%3E%3Crect%20x=%221.75%22%20width=%222%22%20height=%224%22%20rx=%221%22/%3E%3C/svg%3E')] mask-size-[0.34375rem_100%] mask-repeat-space -ms-[0.109375rem] h-1" />
                                    </span>
                            }.into_any() } else { view! {
                                    <StepperSeparator class="bg-ring/40 mask-[url('data:image/svg+xml,%3Csvg%20xmlns=%22http://www.w3.org/2000/svg%22%20viewBox=%220,0,5.5,4%22%3E%3Crect%20x=%221.75%22%20width=%222%22%20height=%224%22%20rx=%221%22/%3E%3C/svg%3E')] mask-size-[0.34375rem_100%] mask-repeat-space m-0 rounded-none! group-data-[orientation=horizontal]/stepper-nav:h-1 data-[state=completed]:bg-success data-[state=completed]:mask-none group-first/step:rounded-s-full! group-last/step:-me-[0.109375rem]" />
                        }.into_any() }}
                        <StepperSeparator class="bg-ring/40 mask-[url('data:image/svg+xml,%3Csvg%20xmlns=%22http://www.w3.org/2000/svg%22%20viewBox=%220,0,5.5,4%22%3E%3Crect%20x=%221.75%22%20width=%222%22%20height=%224%22%20rx=%221%22/%3E%3C/svg%3E')] mask-size-[0.34375rem_100%] mask-repeat-space m-0 rounded-none! group-data-[orientation=horizontal]/stepper-nav:h-1 data-[state=completed]:bg-success data-[state=completed]:mask-none" />
                        <StepperTrigger class="data-[state=inactive]:text-ring relative col-start-1 row-start-2 mt-2 gap-1.5 after:absolute after:-inset-1 @max-2xl:min-w-5.5 @max-2xl:justify-center">
                            <Icon icon=lucide::PACKAGE_CHECK_ICON decorative=false class="size-4" attr:aria-hidden="true" />
                            <StepperTitle class="data-[state=inactive]:text-muted-foreground whitespace-nowrap @max-2xl:sr-only">
                                "Order Placed"
                            </StepperTitle>
                            {move || (1 < current.get()).then(|| view! {
                                    <span class="sr-only">", done"</span>
                            })}
                        </StepperTrigger>
                    </StepperItem>
                    <StepperItem step=2 class="grid grid-cols-[auto_1fr] grid-rows-[1.25rem_auto] not-last:flex-auto">
                        {move || if current.get() == 2 { view! {
                                    <span aria-hidden="true" class=cn!("grid items-center", "grid-cols-[1fr_auto_1fr]")>
                                        <span class="bg-success h-1 group-first/step:rounded-s-full" />
                                        <Badge variant=BadgeVariant::Success class="px-0.75">
                                            <Icon icon=lucide::PLANE_ICON class="size-3.5 rotate-45 rtl:-scale-x-100 rtl:-rotate-45" />
                                        </Badge>
                                        <span class="bg-ring/40 mask-[url('data:image/svg+xml,%3Csvg%20xmlns=%22http://www.w3.org/2000/svg%22%20viewBox=%220,0,5.5,4%22%3E%3Crect%20x=%221.75%22%20width=%222%22%20height=%224%22%20rx=%221%22/%3E%3C/svg%3E')] mask-size-[0.34375rem_100%] mask-repeat-space -ms-[0.109375rem] h-1" />
                                    </span>
                            }.into_any() } else { view! {
                                    <StepperSeparator class="bg-ring/40 mask-[url('data:image/svg+xml,%3Csvg%20xmlns=%22http://www.w3.org/2000/svg%22%20viewBox=%220,0,5.5,4%22%3E%3Crect%20x=%221.75%22%20width=%222%22%20height=%224%22%20rx=%221%22/%3E%3C/svg%3E')] mask-size-[0.34375rem_100%] mask-repeat-space m-0 rounded-none! group-data-[orientation=horizontal]/stepper-nav:h-1 data-[state=completed]:bg-success data-[state=completed]:mask-none group-first/step:rounded-s-full! group-last/step:-me-[0.109375rem]" />
                        }.into_any() }}
                        <StepperSeparator class="bg-ring/40 mask-[url('data:image/svg+xml,%3Csvg%20xmlns=%22http://www.w3.org/2000/svg%22%20viewBox=%220,0,5.5,4%22%3E%3Crect%20x=%221.75%22%20width=%222%22%20height=%224%22%20rx=%221%22/%3E%3C/svg%3E')] mask-size-[0.34375rem_100%] mask-repeat-space m-0 rounded-none! group-data-[orientation=horizontal]/stepper-nav:h-1 data-[state=completed]:bg-success data-[state=completed]:mask-none" />
                        <StepperTrigger class="data-[state=inactive]:text-ring relative col-start-1 row-start-2 mt-2 gap-1.5 after:absolute after:-inset-1 @max-2xl:min-w-5.5 @max-2xl:justify-center">
                            <Icon icon=lucide::CIRCLE_DASHED_ICON decorative=false class="size-4" attr:aria-hidden="true" />
                            <StepperTitle class="data-[state=inactive]:text-muted-foreground whitespace-nowrap @max-2xl:sr-only">
                                "Processing"
                            </StepperTitle>
                            {move || (2 < current.get()).then(|| view! {
                                    <span class="sr-only">", done"</span>
                            })}
                        </StepperTrigger>
                    </StepperItem>
                    <StepperItem step=3 class="grid grid-cols-[auto_1fr] grid-rows-[1.25rem_auto] not-last:flex-auto">
                        {move || if current.get() == 3 { view! {
                                    <span aria-hidden="true" class=cn!("grid items-center", "grid-cols-[1fr_auto_1fr]")>
                                        <span class="bg-success h-1 group-first/step:rounded-s-full" />
                                        <Badge variant=BadgeVariant::Success class="px-0.75">
                                            <Icon icon=lucide::PLANE_ICON class="size-3.5 rotate-45 rtl:-scale-x-100 rtl:-rotate-45" />
                                        </Badge>
                                        <span class="bg-ring/40 mask-[url('data:image/svg+xml,%3Csvg%20xmlns=%22http://www.w3.org/2000/svg%22%20viewBox=%220,0,5.5,4%22%3E%3Crect%20x=%221.75%22%20width=%222%22%20height=%224%22%20rx=%221%22/%3E%3C/svg%3E')] mask-size-[0.34375rem_100%] mask-repeat-space -ms-[0.109375rem] h-1" />
                                    </span>
                            }.into_any() } else { view! {
                                    <StepperSeparator class="bg-ring/40 mask-[url('data:image/svg+xml,%3Csvg%20xmlns=%22http://www.w3.org/2000/svg%22%20viewBox=%220,0,5.5,4%22%3E%3Crect%20x=%221.75%22%20width=%222%22%20height=%224%22%20rx=%221%22/%3E%3C/svg%3E')] mask-size-[0.34375rem_100%] mask-repeat-space m-0 rounded-none! group-data-[orientation=horizontal]/stepper-nav:h-1 data-[state=completed]:bg-success data-[state=completed]:mask-none group-first/step:rounded-s-full! group-last/step:-me-[0.109375rem]" />
                        }.into_any() }}
                        <StepperSeparator class="bg-ring/40 mask-[url('data:image/svg+xml,%3Csvg%20xmlns=%22http://www.w3.org/2000/svg%22%20viewBox=%220,0,5.5,4%22%3E%3Crect%20x=%221.75%22%20width=%222%22%20height=%224%22%20rx=%221%22/%3E%3C/svg%3E')] mask-size-[0.34375rem_100%] mask-repeat-space m-0 rounded-none! group-data-[orientation=horizontal]/stepper-nav:h-1 data-[state=completed]:bg-success data-[state=completed]:mask-none" />
                        <StepperTrigger class="data-[state=inactive]:text-ring relative col-start-1 row-start-2 mt-2 gap-1.5 after:absolute after:-inset-1 @max-2xl:min-w-5.5 @max-2xl:justify-center">
                            <Icon icon=lucide::SEND_ICON decorative=false class="size-4" attr:aria-hidden="true" />
                            <StepperTitle class="data-[state=inactive]:text-muted-foreground whitespace-nowrap @max-2xl:sr-only">
                                "Dispatched"
                            </StepperTitle>
                            {move || (3 < current.get()).then(|| view! {
                                    <span class="sr-only">", done"</span>
                            })}
                        </StepperTrigger>
                    </StepperItem>
                    <StepperItem step=4 class="grid grid-cols-[auto_1fr] grid-rows-[1.25rem_auto] not-last:flex-auto">
                        {move || if current.get() == 4 { view! {
                                    <span aria-hidden="true" class=cn!("grid items-center", "grid-cols-[1fr_auto_1fr]")>
                                        <span class="bg-success h-1 group-first/step:rounded-s-full" />
                                        <Badge variant=BadgeVariant::Success class="px-0.75">
                                            <Icon icon=lucide::PLANE_ICON class="size-3.5 rotate-45 rtl:-scale-x-100 rtl:-rotate-45" />
                                        </Badge>
                                        <span class="bg-ring/40 mask-[url('data:image/svg+xml,%3Csvg%20xmlns=%22http://www.w3.org/2000/svg%22%20viewBox=%220,0,5.5,4%22%3E%3Crect%20x=%221.75%22%20width=%222%22%20height=%224%22%20rx=%221%22/%3E%3C/svg%3E')] mask-size-[0.34375rem_100%] mask-repeat-space -ms-[0.109375rem] h-1" />
                                    </span>
                            }.into_any() } else { view! {
                                    <StepperSeparator class="bg-ring/40 mask-[url('data:image/svg+xml,%3Csvg%20xmlns=%22http://www.w3.org/2000/svg%22%20viewBox=%220,0,5.5,4%22%3E%3Crect%20x=%221.75%22%20width=%222%22%20height=%224%22%20rx=%221%22/%3E%3C/svg%3E')] mask-size-[0.34375rem_100%] mask-repeat-space m-0 rounded-none! group-data-[orientation=horizontal]/stepper-nav:h-1 data-[state=completed]:bg-success data-[state=completed]:mask-none group-first/step:rounded-s-full! group-last/step:-me-[0.109375rem]" />
                        }.into_any() }}
                        <StepperSeparator class="bg-ring/40 mask-[url('data:image/svg+xml,%3Csvg%20xmlns=%22http://www.w3.org/2000/svg%22%20viewBox=%220,0,5.5,4%22%3E%3Crect%20x=%221.75%22%20width=%222%22%20height=%224%22%20rx=%221%22/%3E%3C/svg%3E')] mask-size-[0.34375rem_100%] mask-repeat-space m-0 rounded-none! group-data-[orientation=horizontal]/stepper-nav:h-1 data-[state=completed]:bg-success data-[state=completed]:mask-none" />
                        <StepperTrigger class="data-[state=inactive]:text-ring relative col-start-1 row-start-2 mt-2 gap-1.5 after:absolute after:-inset-1 @max-2xl:min-w-5.5 @max-2xl:justify-center">
                            <Icon icon=lucide::PLANE_TAKEOFF_ICON decorative=false class="size-4" attr:aria-hidden="true" />
                            <StepperTitle class="data-[state=inactive]:text-muted-foreground whitespace-nowrap @max-2xl:sr-only">
                                "In Transit"
                            </StepperTitle>
                            {move || (4 < current.get()).then(|| view! {
                                    <span class="sr-only">", done"</span>
                            })}
                        </StepperTrigger>
                    </StepperItem>
                    <StepperItem step=5 class="grid grid-cols-[auto_1fr] grid-rows-[1.25rem_auto] not-last:flex-auto">
                        {move || if current.get() == 5 { view! {
                                    <span aria-hidden="true" class=cn!("grid items-center", "grid-cols-[1fr_auto_1fr]")>
                                        <span class="bg-success h-1 group-first/step:rounded-s-full" />
                                        <Badge variant=BadgeVariant::Success class="px-0.75">
                                            <Icon icon=lucide::PLANE_ICON class="size-3.5 rotate-45 rtl:-scale-x-100 rtl:-rotate-45" />
                                        </Badge>
                                        <span class="bg-ring/40 mask-[url('data:image/svg+xml,%3Csvg%20xmlns=%22http://www.w3.org/2000/svg%22%20viewBox=%220,0,5.5,4%22%3E%3Crect%20x=%221.75%22%20width=%222%22%20height=%224%22%20rx=%221%22/%3E%3C/svg%3E')] mask-size-[0.34375rem_100%] mask-repeat-space -ms-[0.109375rem] h-1" />
                                    </span>
                            }.into_any() } else { view! {
                                    <StepperSeparator class="bg-ring/40 mask-[url('data:image/svg+xml,%3Csvg%20xmlns=%22http://www.w3.org/2000/svg%22%20viewBox=%220,0,5.5,4%22%3E%3Crect%20x=%221.75%22%20width=%222%22%20height=%224%22%20rx=%221%22/%3E%3C/svg%3E')] mask-size-[0.34375rem_100%] mask-repeat-space m-0 rounded-none! group-data-[orientation=horizontal]/stepper-nav:h-1 data-[state=completed]:bg-success data-[state=completed]:mask-none group-first/step:rounded-s-full! group-last/step:-me-[0.109375rem]" />
                        }.into_any() }}
                        <StepperSeparator class="bg-ring/40 mask-[url('data:image/svg+xml,%3Csvg%20xmlns=%22http://www.w3.org/2000/svg%22%20viewBox=%220,0,5.5,4%22%3E%3Crect%20x=%221.75%22%20width=%222%22%20height=%224%22%20rx=%221%22/%3E%3C/svg%3E')] mask-size-[0.34375rem_100%] mask-repeat-space m-0 rounded-none! group-data-[orientation=horizontal]/stepper-nav:h-1 data-[state=completed]:bg-success data-[state=completed]:mask-none" />
                        <StepperTrigger class="data-[state=inactive]:text-ring relative col-start-1 row-start-2 mt-2 gap-1.5 after:absolute after:-inset-1 @max-2xl:min-w-5.5 @max-2xl:justify-center">
                            <Icon icon=lucide::SCAN_LINE_ICON decorative=false class="size-4" attr:aria-hidden="true" />
                            <StepperTitle class="data-[state=inactive]:text-muted-foreground whitespace-nowrap @max-2xl:sr-only">
                                "Customs"
                            </StepperTitle>
                            {move || (5 < current.get()).then(|| view! {
                                    <span class="sr-only">", done"</span>
                            })}
                        </StepperTrigger>
                    </StepperItem>
                    <StepperItem step=6 class="grid grid-cols-[auto_1fr] grid-rows-[1.25rem_auto] not-last:flex-auto">
                        {move || if current.get() == 6 { view! {
                                    <span aria-hidden="true" class=cn!("grid items-center", "grid-cols-[1fr_auto]")>
                                        <span class="bg-success h-1 group-first/step:rounded-s-full" />
                                        <Badge variant=BadgeVariant::Success class="px-0.75">
                                            <Icon icon=lucide::PLANE_ICON class="size-3.5 rotate-45 rtl:-scale-x-100 rtl:-rotate-45" />
                                        </Badge>
                                    </span>
                            }.into_any() } else { view! {
                                    <StepperSeparator class="bg-ring/40 mask-[url('data:image/svg+xml,%3Csvg%20xmlns=%22http://www.w3.org/2000/svg%22%20viewBox=%220,0,5.5,4%22%3E%3Crect%20x=%221.75%22%20width=%222%22%20height=%224%22%20rx=%221%22/%3E%3C/svg%3E')] mask-size-[0.34375rem_100%] mask-repeat-space m-0 rounded-none! group-data-[orientation=horizontal]/stepper-nav:h-1 data-[state=completed]:bg-success data-[state=completed]:mask-none group-first/step:rounded-s-full! group-last/step:-me-[0.109375rem]" />
                        }.into_any() }}
                        <StepperTrigger tabindex=Signal::derive(move || if current.get() > 6 { Some(0) } else { None }) class="data-[state=inactive]:text-ring relative col-start-1 row-start-2 mt-2 gap-1.5 after:absolute after:-inset-1 @max-2xl:min-w-5.5 @max-2xl:justify-center">
                            <Icon icon=lucide::CIRCLE_CHECK_ICON decorative=false class="size-4" attr:aria-hidden="true" />
                            <StepperTitle class="data-[state=inactive]:text-muted-foreground whitespace-nowrap @max-2xl:sr-only">
                                "Delivered"
                            </StepperTitle>
                            {move || (6 < current.get()).then(|| view! {
                                    <span class="sr-only">", done"</span>
                            })}
                        </StepperTrigger>
                    </StepperItem>
                </StepperNav>
            </div>
            <StepperPanel class="mt-6 text-center">
                <StepperContent value=1>
                    <p class="text-sm font-medium">"Order Placed"</p>
                    <p class="text-muted-foreground text-sm">
                        "Payment confirmed and the order sent to the warehouse."
                    </p>
                </StepperContent>
                <StepperContent value=2>
                    <p class="text-sm font-medium">"Processing"</p>
                    <p class="text-muted-foreground text-sm">
                        "Items picked, packed and labelled at the Rotterdam hub."
                    </p>
                </StepperContent>
                <StepperContent value=3>
                    <p class="text-sm font-medium">"Dispatched"</p>
                    <p class="text-muted-foreground text-sm">
                        "Handed to the carrier as 2 parcels under one waybill."
                    </p>
                </StepperContent>
                <StepperContent value=4>
                    <p class="text-sm font-medium">"In Transit"</p>
                    <p class="text-muted-foreground text-sm">
                        "Flying from Amsterdam to New York, landing in about 6 hours."
                    </p>
                </StepperContent>
                <StepperContent value=5>
                    <p class="text-sm font-medium">"Customs"</p>
                    <p class="text-muted-foreground text-sm">
                        "Import clearance at JFK, usually done within a day."
                    </p>
                </StepperContent>
                <StepperContent value=6>
                    <p class="text-sm font-medium">"Delivered"</p>
                    <p class="text-muted-foreground text-sm">
                        "Expected at your door on Mar 7 before 18:00."
                    </p>
                </StepperContent>
                <StepperContent value=7>
                    <p class="text-sm font-medium">"Delivered"</p>
                    <p class="text-muted-foreground text-sm">
                        "Both parcels arrived and the order is complete."
                    </p>
                </StepperContent>
                <div class="mt-3 flex justify-center gap-2">
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm disabled=Signal::derive(move || current.get() == 1) on:click=move |_| {
                            let step = current.get() - 1;
                            current.set(step);
                            if step == 1 { let _ = next_ref.get_untracked().map(|el| el.focus()); }
                            if step > 6 { let _ = prev_ref.get_untracked().map(|el| el.focus()); }
                        } {..} node_ref=prev_ref>
                        "Previous"
                    </Button>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm disabled=Signal::derive(move || current.get() > 6) on:click=move |_| {
                            let step = current.get() + 1;
                            current.set(step);
                            if step == 1 { let _ = next_ref.get_untracked().map(|el| el.focus()); }
                            if step > 6 { let _ = prev_ref.get_untracked().map(|el| el.focus()); }
                        } {..} node_ref=next_ref>
                        "Next"
                    </Button>
                </div>
            </StepperPanel>
        </Stepper>
    }
}
