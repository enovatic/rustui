use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CStepper30() -> impl IntoView {
    let current = RwSignal::new(6);
    let prev_ref = NodeRef::<leptos::html::Button>::new();
    let next_ref = NodeRef::<leptos::html::Button>::new();
    let row_ref = NodeRef::<leptos::html::Div>::new();
    keep_tab_in_view(row_ref, current);
    view! {
        <Stepper value=current on_value_change=move |next| current.set(next) class="w-full max-w-200" attr:aria-label="Freight route">
            <div class="@container relative -mx-1 overflow-x-auto px-1 pt-4.5 pb-1" node_ref=row_ref>
                <StepperNav class="min-w-max">
                    <StepperItem step=1>
                        <StepperTrigger attr:aria-label="Pickup, Memphis, TN">
                            <StepperIndicator class="border-input/50 size-7.5 border bg-transparent data-[state=active]:bg-transparent data-[state=completed]:bg-transparent">
                                <IconTile variant=IconTileVariant::Solid size=IconTileSize::Xs radius=IconTileRadius::Full class=cn!("bg-input text-foreground [--icon-tile-icon-size:--spacing(3)]") attr:aria-hidden="true">
                                    <Icon icon=lucide::PACKAGE_PLUS_ICON />
                                </IconTile>
                            </StepperIndicator>
                        </StepperTrigger>
                        <div class="relative mx-1 flex min-w-3 flex-1 items-center self-stretch">
                            <StepperSeparator class="from-input/80 to-input/80 data-[state=active]:from-success/24 data-[state=active]:to-success/80 -mx-0.5 bg-transparent bg-linear-to-r mask-[url('data:image/svg+xml,%3Csvg%20xmlns=%22http://www.w3.org/2000/svg%22%20viewBox=%220,0,6,6%22%3E%3Crect%20x=%222%22%20width=%222%22%20height=%226%22%20rx=%221%22/%3E%3C/svg%3E')] mask-size-[0.375rem_100%] mask-repeat-space group-data-[orientation=horizontal]/stepper-nav:h-1.5 rtl:bg-linear-to-l" />
                            {move || (current.get() == 1).then(|| view! {
                                    <Badge variant=BadgeVariant::Success class=cn!("pointer-events-none absolute inset-x-0 mx-auto", "-top-3.5") attr:aria-hidden="true">
                                        <Icon icon=lucide::TRUCK_ICON class="rtl:-scale-x-100" />
                                    </Badge>
                            })}
                        </div>
                    </StepperItem>
                    <StepperItem step=2 class=cn!("@xl:w-17.5 @xl:not-last:flex-none")>
                        <StepperTrigger attr:aria-label="Overnight rest, Amarillo, TX">
                            <StepperIndicator class="border-input/50 size-7.5 border bg-transparent data-[state=active]:bg-transparent data-[state=completed]:bg-transparent">
                                <IconTile variant=IconTileVariant::Solid size=IconTileSize::Xs radius=IconTileRadius::Full class=cn!("bg-input text-foreground [--icon-tile-icon-size:--spacing(3)]") attr:aria-hidden="true">
                                    <Icon icon=lucide::MOON_ICON />
                                </IconTile>
                            </StepperIndicator>
                        </StepperTrigger>
                        <div class="relative mx-1 flex min-w-3 flex-1 items-center self-stretch">
                            <StepperSeparator class="from-input/80 to-input/80 data-[state=active]:from-success/24 data-[state=active]:to-success/80 -mx-0.5 bg-transparent bg-linear-to-r mask-[url('data:image/svg+xml,%3Csvg%20xmlns=%22http://www.w3.org/2000/svg%22%20viewBox=%220,0,6,6%22%3E%3Crect%20x=%222%22%20width=%222%22%20height=%226%22%20rx=%221%22/%3E%3C/svg%3E')] mask-size-[0.375rem_100%] mask-repeat-space group-data-[orientation=horizontal]/stepper-nav:h-1.5 rtl:bg-linear-to-l" />
                            <Badge variant=BadgeVariant::Invert class="pointer-events-none absolute inset-0 m-auto @max-xl:hidden" attr:aria-hidden="true">
                                "8H"
                            </Badge>
                            {move || (current.get() == 2).then(|| view! {
                                    <Badge variant=BadgeVariant::Success class=cn!("pointer-events-none absolute inset-x-0 mx-auto", "-top-4.5") attr:aria-hidden="true">
                                        <Icon icon=lucide::TRUCK_ICON class="rtl:-scale-x-100" />
                                    </Badge>
                            })}
                        </div>
                    </StepperItem>
                    <StepperItem step=3>
                        <StepperTrigger attr:aria-label="Back on the road, Amarillo, TX">
                            <StepperIndicator class="border-input/50 size-7.5 border bg-transparent data-[state=active]:bg-transparent data-[state=completed]:bg-transparent">
                                <IconTile variant=IconTileVariant::Solid size=IconTileSize::Xs radius=IconTileRadius::Full class=cn!("bg-input text-foreground [--icon-tile-icon-size:--spacing(3)]") attr:aria-hidden="true">
                                    <Icon icon=lucide::SUN_ICON />
                                </IconTile>
                            </StepperIndicator>
                        </StepperTrigger>
                        <div class="relative mx-1 flex min-w-3 flex-1 items-center self-stretch">
                            <StepperSeparator class="from-input/80 to-input/80 data-[state=active]:from-success/24 data-[state=active]:to-success/80 -mx-0.5 bg-transparent bg-linear-to-r mask-[url('data:image/svg+xml,%3Csvg%20xmlns=%22http://www.w3.org/2000/svg%22%20viewBox=%220,0,6,6%22%3E%3Crect%20x=%222%22%20width=%222%22%20height=%226%22%20rx=%221%22/%3E%3C/svg%3E')] mask-size-[0.375rem_100%] mask-repeat-space group-data-[orientation=horizontal]/stepper-nav:h-1.5 rtl:bg-linear-to-l" />
                            {move || (current.get() == 3).then(|| view! {
                                    <Badge variant=BadgeVariant::Success class=cn!("pointer-events-none absolute inset-x-0 mx-auto", "-top-3.5") attr:aria-hidden="true">
                                        <Icon icon=lucide::TRUCK_ICON class="rtl:-scale-x-100" />
                                    </Badge>
                            })}
                        </div>
                    </StepperItem>
                    <StepperItem step=4>
                        <StepperTrigger attr:aria-label="Fuel stop, Gallup, NM">
                            <StepperIndicator class="border-input/50 size-7.5 border bg-transparent data-[state=active]:bg-transparent data-[state=completed]:bg-transparent">
                                <IconTile variant=IconTileVariant::Solid size=IconTileSize::Xs radius=IconTileRadius::Full class=cn!("bg-input text-foreground [--icon-tile-icon-size:--spacing(3)]") attr:aria-hidden="true">
                                    <Icon icon=lucide::FUEL_ICON />
                                </IconTile>
                            </StepperIndicator>
                        </StepperTrigger>
                        <div class="relative mx-1 flex min-w-3 flex-1 items-center self-stretch">
                            <StepperSeparator class="from-input/80 to-input/80 data-[state=active]:from-success/24 data-[state=active]:to-success/80 -mx-0.5 bg-transparent bg-linear-to-r mask-[url('data:image/svg+xml,%3Csvg%20xmlns=%22http://www.w3.org/2000/svg%22%20viewBox=%220,0,6,6%22%3E%3Crect%20x=%222%22%20width=%222%22%20height=%226%22%20rx=%221%22/%3E%3C/svg%3E')] mask-size-[0.375rem_100%] mask-repeat-space group-data-[orientation=horizontal]/stepper-nav:h-1.5 rtl:bg-linear-to-l" />
                            {move || (current.get() == 4).then(|| view! {
                                    <Badge variant=BadgeVariant::Success class=cn!("pointer-events-none absolute inset-x-0 mx-auto", "-top-3.5") attr:aria-hidden="true">
                                        <Icon icon=lucide::TRUCK_ICON class="rtl:-scale-x-100" />
                                    </Badge>
                            })}
                        </div>
                    </StepperItem>
                    <StepperItem step=5 class=cn!("@xl:w-17.5 @xl:not-last:flex-none")>
                        <StepperTrigger attr:aria-label="Overnight rest, Kingman, AZ">
                            <StepperIndicator class="border-input/50 size-7.5 border bg-transparent data-[state=active]:bg-transparent data-[state=completed]:bg-transparent">
                                <IconTile variant=IconTileVariant::Solid size=IconTileSize::Xs radius=IconTileRadius::Full class=cn!("bg-input text-foreground [--icon-tile-icon-size:--spacing(3)]") attr:aria-hidden="true">
                                    <Icon icon=lucide::MOON_ICON />
                                </IconTile>
                            </StepperIndicator>
                        </StepperTrigger>
                        <div class="relative mx-1 flex min-w-3 flex-1 items-center self-stretch">
                            <StepperSeparator class="from-input/80 to-input/80 data-[state=active]:from-success/24 data-[state=active]:to-success/80 -mx-0.5 bg-transparent bg-linear-to-r mask-[url('data:image/svg+xml,%3Csvg%20xmlns=%22http://www.w3.org/2000/svg%22%20viewBox=%220,0,6,6%22%3E%3Crect%20x=%222%22%20width=%222%22%20height=%226%22%20rx=%221%22/%3E%3C/svg%3E')] mask-size-[0.375rem_100%] mask-repeat-space group-data-[orientation=horizontal]/stepper-nav:h-1.5 rtl:bg-linear-to-l" />
                            <Badge variant=BadgeVariant::Invert class="pointer-events-none absolute inset-0 m-auto @max-xl:hidden" attr:aria-hidden="true">
                                "8H"
                            </Badge>
                            {move || (current.get() == 5).then(|| view! {
                                    <Badge variant=BadgeVariant::Success class=cn!("pointer-events-none absolute inset-x-0 mx-auto", "-top-4.5") attr:aria-hidden="true">
                                        <Icon icon=lucide::TRUCK_ICON class="rtl:-scale-x-100" />
                                    </Badge>
                            })}
                        </div>
                    </StepperItem>
                    <StepperItem step=6>
                        <StepperTrigger attr:aria-label="Back on the road, Kingman, AZ">
                            <StepperIndicator class="border-input/50 size-7.5 border bg-transparent data-[state=active]:bg-transparent data-[state=completed]:bg-transparent">
                                <IconTile variant=IconTileVariant::Solid size=IconTileSize::Xs radius=IconTileRadius::Full class=cn!("bg-input text-foreground [--icon-tile-icon-size:--spacing(3)]") attr:aria-hidden="true">
                                    <Icon icon=lucide::SUN_ICON />
                                </IconTile>
                            </StepperIndicator>
                        </StepperTrigger>
                        <div class="relative mx-1 flex min-w-3 flex-1 items-center self-stretch">
                            <StepperSeparator class="from-input/80 to-input/80 data-[state=active]:from-success/24 data-[state=active]:to-success/80 -mx-0.5 bg-transparent bg-linear-to-r mask-[url('data:image/svg+xml,%3Csvg%20xmlns=%22http://www.w3.org/2000/svg%22%20viewBox=%220,0,6,6%22%3E%3Crect%20x=%222%22%20width=%222%22%20height=%226%22%20rx=%221%22/%3E%3C/svg%3E')] mask-size-[0.375rem_100%] mask-repeat-space group-data-[orientation=horizontal]/stepper-nav:h-1.5 rtl:bg-linear-to-l" />
                            {move || (current.get() == 6).then(|| view! {
                                    <Badge variant=BadgeVariant::Success class=cn!("pointer-events-none absolute inset-x-0 mx-auto", "-top-3.5") attr:aria-hidden="true">
                                        <Icon icon=lucide::TRUCK_ICON class="rtl:-scale-x-100" />
                                    </Badge>
                            })}
                        </div>
                    </StepperItem>
                    <StepperItem step=7>
                        <StepperTrigger tabindex=Signal::derive(move || if current.get() > 7 { Some(0) } else { None }) attr:aria-label="Delivery, Los Angeles, CA">
                            <StepperIndicator class="border-input/50 size-7.5 border bg-transparent data-[state=active]:bg-transparent data-[state=completed]:bg-transparent">
                                <IconTile variant=IconTileVariant::Solid size=IconTileSize::Xs radius=IconTileRadius::Full class=Signal::derive(move || cn!("bg-input text-foreground [--icon-tile-icon-size:--spacing(3)]", if 7 <= current.get() { "bg-success text-white" } else { "" })) attr:aria-hidden="true">
                                    <Icon icon=lucide::FLAG_ICON />
                                </IconTile>
                            </StepperIndicator>
                        </StepperTrigger>
                    </StepperItem>
                </StepperNav>
            </div>
            <StepperPanel class="mt-5 text-center">
                <StepperContent value=1>
                    <p class="text-muted-foreground flex items-center justify-center gap-1.5 text-xs whitespace-nowrap">
                        "Memphis, TN"
                        <span aria-hidden="true" class="bg-muted-foreground/40 size-1 shrink-0 rounded-full" />
                        "km "
                        {"0"}
                    </p>
                    <p class="text-sm font-medium">"Pickup"</p>
                    <p class="text-muted-foreground text-sm">
                        "24 pallets loaded and sealed, westbound on I-40."
                    </p>
                </StepperContent>
                <StepperContent value=2>
                    <p class="text-muted-foreground flex items-center justify-center gap-1.5 text-xs whitespace-nowrap">
                        "Amarillo, TX"
                        <span aria-hidden="true" class="bg-muted-foreground/40 size-1 shrink-0 rounded-full" />
                        "km "
                        {"1,155"}
                    </p>
                    <p class="text-sm font-medium">"Overnight rest"</p>
                    <p class="text-muted-foreground text-sm">
                        "8 hours in the sleeper berth before the next shift."
                    </p>
                </StepperContent>
                <StepperContent value=3>
                    <p class="text-muted-foreground flex items-center justify-center gap-1.5 text-xs whitespace-nowrap">
                        "Amarillo, TX"
                        <span aria-hidden="true" class="bg-muted-foreground/40 size-1 shrink-0 rounded-full" />
                        "km "
                        {"1,155"}
                    </p>
                    <p class="text-sm font-medium">"Back on the road"</p>
                    <p class="text-muted-foreground text-sm">
                        "A fresh 11-hour driving window, 1,735 km to go."
                    </p>
                </StepperContent>
                <StepperContent value=4>
                    <p class="text-muted-foreground flex items-center justify-center gap-1.5 text-xs whitespace-nowrap">
                        "Gallup, NM"
                        <span aria-hidden="true" class="bg-muted-foreground/40 size-1 shrink-0 rounded-full" />
                        "km "
                        {"1,840"}
                    </p>
                    <p class="text-sm font-medium">"Fuel stop"</p>
                    <p class="text-muted-foreground text-sm">
                        "Refueled with 410 L of diesel and checked the tires."
                    </p>
                </StepperContent>
                <StepperContent value=5>
                    <p class="text-muted-foreground flex items-center justify-center gap-1.5 text-xs whitespace-nowrap">
                        "Kingman, AZ"
                        <span aria-hidden="true" class="bg-muted-foreground/40 size-1 shrink-0 rounded-full" />
                        "km "
                        {"2,375"}
                    </p>
                    <p class="text-sm font-medium">"Overnight rest"</p>
                    <p class="text-muted-foreground text-sm">
                        "8 hours in the sleeper berth, 515 km from delivery."
                    </p>
                </StepperContent>
                <StepperContent value=6>
                    <p class="text-muted-foreground flex items-center justify-center gap-1.5 text-xs whitespace-nowrap">
                        "Kingman, AZ"
                        <span aria-hidden="true" class="bg-muted-foreground/40 size-1 shrink-0 rounded-full" />
                        "km "
                        {"2,375"}
                    </p>
                    <p class="text-sm font-medium">"Back on the road"</p>
                    <p class="text-muted-foreground text-sm">
                        "On I-40 to Barstow, then I-15 into Los Angeles."
                    </p>
                </StepperContent>
                <StepperContent value=7>
                    <p class="text-muted-foreground flex items-center justify-center gap-1.5 text-xs whitespace-nowrap">
                        "Los Angeles, CA"
                        <span aria-hidden="true" class="bg-muted-foreground/40 size-1 shrink-0 rounded-full" />
                        "km "
                        {"2,890"}
                    </p>
                    <p class="text-sm font-medium">"Delivery"</p>
                    <p class="text-muted-foreground text-sm">
                        "Signed for at dock 4 by the receiving clerk."
                    </p>
                </StepperContent>
                <StepperContent value=8>
                    <p class="text-muted-foreground text-xs">
                        "All "
                        {"7"}
                        {" stops done"}
                    </p>
                    <p class="text-sm font-medium">"Trip complete"</p>
                    <p class="text-muted-foreground text-sm">
                        "The load is signed for and the trip is closed."
                    </p>
                </StepperContent>
                <div class="mt-3 flex justify-center gap-2">
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm disabled=Signal::derive(move || current.get() == 1) on:click=move |_| {
                            let step = current.get() - 1;
                            current.set(step);
                            if step == 1 { let _ = next_ref.get_untracked().map(|el| el.focus()); }
                            if step > 7 { let _ = prev_ref.get_untracked().map(|el| el.focus()); }
                        } {..} node_ref=prev_ref>
                        "Previous"
                    </Button>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm disabled=Signal::derive(move || current.get() > 7) on:click=move |_| {
                            let step = current.get() + 1;
                            current.set(step);
                            if step == 1 { let _ = next_ref.get_untracked().map(|el| el.focus()); }
                            if step > 7 { let _ = prev_ref.get_untracked().map(|el| el.focus()); }
                        } {..} node_ref=next_ref>
                        "Next"
                    </Button>
                </div>
            </StepperPanel>
        </Stepper>
    }
}
