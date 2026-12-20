use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CStepper32() -> impl IntoView {
    let current = RwSignal::new(3);
    let prev_ref = NodeRef::<leptos::html::Button>::new();
    let next_ref = NodeRef::<leptos::html::Button>::new();
    let row_ref = NodeRef::<leptos::html::Div>::new();
    keep_tab_in_view(row_ref, current);
    view! {
        <Stepper value=current on_value_change=move |next| current.set(next) class="flex max-w-4xl flex-col gap-6" attr:aria-label="Sales pipeline">
            <div class="@container relative -m-1 overflow-x-auto p-1" node_ref=row_ref>
                <StepperNav class="flex min-w-max justify-center">
                    <StepperItem step=1 class="pointer-events-none not-last:flex-none has-focus-visible:z-10 has-focus-visible:[filter:drop-shadow(1.5px_0_var(--color-ring))_drop-shadow(-1.5px_0_var(--color-ring))_drop-shadow(0_1.5px_var(--color-ring))_drop-shadow(0_-1.5px_var(--color-ring))]">
                        <StepperTrigger class=cn!("relative isolate bg-background after:absolute after:inset-0 after:-z-10 after:rounded-[inherit] -ms-3.5 rounded-none [--arrow:--spacing(4)] [--notch:--spacing(4)] group-first/step:ms-0 group-first/step:rounded-s-[calc(var(--radius-sm)-2px)] group-first/step:[--notch:0px] group-last/step:rounded-e-[calc(var(--radius-sm)-2px)] group-last/step:[--arrow:0px] [clip-path:polygon(calc(var(--notch)*0.167)_0,calc(100%_-_var(--arrow)*1.113)_0,calc(100%_-_var(--arrow)*1.01)_0.98%,calc(100%_-_var(--arrow)*0.926)_3.73%,calc(100%_-_var(--arrow)*0.148)_42.62%,calc(100%_-_var(--arrow)*0.092)_47.38%,calc(100%_-_var(--arrow)*0.092)_52.62%,calc(100%_-_var(--arrow)*0.148)_57.38%,calc(100%_-_var(--arrow)*0.926)_96.27%,calc(100%_-_var(--arrow)*1.01)_99.02%,calc(100%_-_var(--arrow)*1.113)_100%,calc(var(--notch)*0.167)_100%,calc(var(--notch)*0.111)_94.45%,calc(var(--notch)*0.852)_57.38%,calc(var(--notch)*0.908)_52.62%,calc(var(--notch)*0.908)_47.38%,calc(var(--notch)*0.852)_42.62%,calc(var(--notch)*0.111)_5.55%)] rtl:[clip-path:polygon(calc(100%_-_var(--notch)*0.167)_0,calc(var(--arrow)*1.113)_0,calc(var(--arrow)*1.01)_0.98%,calc(var(--arrow)*0.926)_3.73%,calc(var(--arrow)*0.148)_42.62%,calc(var(--arrow)*0.092)_47.38%,calc(var(--arrow)*0.092)_52.62%,calc(var(--arrow)*0.148)_57.38%,calc(var(--arrow)*0.926)_96.27%,calc(var(--arrow)*1.01)_99.02%,calc(var(--arrow)*1.113)_100%,calc(100%_-_var(--notch)*0.167)_100%,calc(100%_-_var(--notch)*0.111)_94.45%,calc(100%_-_var(--notch)*0.852)_57.38%,calc(100%_-_var(--notch)*0.908)_52.62%,calc(100%_-_var(--notch)*0.908)_47.38%,calc(100%_-_var(--notch)*0.852)_42.62%,calc(100%_-_var(--notch)*0.111)_5.55%)]", "after:bg-input/40 not-data-[state=active]:hover:after:bg-input/60 data-[state=completed]:after:bg-input/50 pointer-events-auto h-9 gap-1.5 ps-6.5 pe-6 group-first/step:ps-3 group-last/step:pe-3 data-[state=active]:text-white data-[state=active]:after:bg-blue-500")>
                            <IconTile variant=IconTileVariant::Frame size=IconTileSize::Xs attr:aria-hidden="true" class="bg-input/30 group-data-[state=completed]/step:bg-input/60 after:border-ring/30 overflow-hidden border-0 text-xs leading-none font-medium [--icon-tile-size:--spacing(5)] group-data-[state=active]/step:bg-white/20 group-data-[state=active]/step:text-blue-500 after:border-[0.5px] after:shadow-sm group-data-[state=active]/step:after:border-blue-500 group-data-[state=active]/step:after:bg-white">
                                "1"
                            </IconTile>
                            <StepperTitle class="whitespace-nowrap @max-4xl:not-data-[state=active]:sr-only @max-sm:sr-only">
                                "Lead"
                            </StepperTitle>
                            {move || (1 < current.get()).then(|| view! {
                                    <span class="sr-only">", completed"</span>
                            })}
                        </StepperTrigger>
                    </StepperItem>
                    <StepperItem step=2 class="pointer-events-none not-last:flex-none has-focus-visible:z-10 has-focus-visible:[filter:drop-shadow(1.5px_0_var(--color-ring))_drop-shadow(-1.5px_0_var(--color-ring))_drop-shadow(0_1.5px_var(--color-ring))_drop-shadow(0_-1.5px_var(--color-ring))]">
                        <StepperTrigger class=cn!("relative isolate bg-background after:absolute after:inset-0 after:-z-10 after:rounded-[inherit] -ms-3.5 rounded-none [--arrow:--spacing(4)] [--notch:--spacing(4)] group-first/step:ms-0 group-first/step:rounded-s-[calc(var(--radius-sm)-2px)] group-first/step:[--notch:0px] group-last/step:rounded-e-[calc(var(--radius-sm)-2px)] group-last/step:[--arrow:0px] [clip-path:polygon(calc(var(--notch)*0.167)_0,calc(100%_-_var(--arrow)*1.113)_0,calc(100%_-_var(--arrow)*1.01)_0.98%,calc(100%_-_var(--arrow)*0.926)_3.73%,calc(100%_-_var(--arrow)*0.148)_42.62%,calc(100%_-_var(--arrow)*0.092)_47.38%,calc(100%_-_var(--arrow)*0.092)_52.62%,calc(100%_-_var(--arrow)*0.148)_57.38%,calc(100%_-_var(--arrow)*0.926)_96.27%,calc(100%_-_var(--arrow)*1.01)_99.02%,calc(100%_-_var(--arrow)*1.113)_100%,calc(var(--notch)*0.167)_100%,calc(var(--notch)*0.111)_94.45%,calc(var(--notch)*0.852)_57.38%,calc(var(--notch)*0.908)_52.62%,calc(var(--notch)*0.908)_47.38%,calc(var(--notch)*0.852)_42.62%,calc(var(--notch)*0.111)_5.55%)] rtl:[clip-path:polygon(calc(100%_-_var(--notch)*0.167)_0,calc(var(--arrow)*1.113)_0,calc(var(--arrow)*1.01)_0.98%,calc(var(--arrow)*0.926)_3.73%,calc(var(--arrow)*0.148)_42.62%,calc(var(--arrow)*0.092)_47.38%,calc(var(--arrow)*0.092)_52.62%,calc(var(--arrow)*0.148)_57.38%,calc(var(--arrow)*0.926)_96.27%,calc(var(--arrow)*1.01)_99.02%,calc(var(--arrow)*1.113)_100%,calc(100%_-_var(--notch)*0.167)_100%,calc(100%_-_var(--notch)*0.111)_94.45%,calc(100%_-_var(--notch)*0.852)_57.38%,calc(100%_-_var(--notch)*0.908)_52.62%,calc(100%_-_var(--notch)*0.908)_47.38%,calc(100%_-_var(--notch)*0.852)_42.62%,calc(100%_-_var(--notch)*0.111)_5.55%)]", "after:bg-input/40 not-data-[state=active]:hover:after:bg-input/60 data-[state=completed]:after:bg-input/50 pointer-events-auto h-9 gap-1.5 ps-6.5 pe-6 group-first/step:ps-3 group-last/step:pe-3 data-[state=active]:text-white data-[state=active]:after:bg-blue-500")>
                            <IconTile variant=IconTileVariant::Frame size=IconTileSize::Xs attr:aria-hidden="true" class="bg-input/30 group-data-[state=completed]/step:bg-input/60 after:border-ring/30 overflow-hidden border-0 text-xs leading-none font-medium [--icon-tile-size:--spacing(5)] group-data-[state=active]/step:bg-white/20 group-data-[state=active]/step:text-blue-500 after:border-[0.5px] after:shadow-sm group-data-[state=active]/step:after:border-blue-500 group-data-[state=active]/step:after:bg-white">
                                "2"
                            </IconTile>
                            <StepperTitle class="whitespace-nowrap @max-4xl:not-data-[state=active]:sr-only @max-sm:sr-only">
                                "Contact"
                            </StepperTitle>
                            {move || (2 < current.get()).then(|| view! {
                                    <span class="sr-only">", completed"</span>
                            })}
                        </StepperTrigger>
                    </StepperItem>
                    <StepperItem step=3 class="pointer-events-none not-last:flex-none has-focus-visible:z-10 has-focus-visible:[filter:drop-shadow(1.5px_0_var(--color-ring))_drop-shadow(-1.5px_0_var(--color-ring))_drop-shadow(0_1.5px_var(--color-ring))_drop-shadow(0_-1.5px_var(--color-ring))]">
                        <StepperTrigger class=cn!("relative isolate bg-background after:absolute after:inset-0 after:-z-10 after:rounded-[inherit] -ms-3.5 rounded-none [--arrow:--spacing(4)] [--notch:--spacing(4)] group-first/step:ms-0 group-first/step:rounded-s-[calc(var(--radius-sm)-2px)] group-first/step:[--notch:0px] group-last/step:rounded-e-[calc(var(--radius-sm)-2px)] group-last/step:[--arrow:0px] [clip-path:polygon(calc(var(--notch)*0.167)_0,calc(100%_-_var(--arrow)*1.113)_0,calc(100%_-_var(--arrow)*1.01)_0.98%,calc(100%_-_var(--arrow)*0.926)_3.73%,calc(100%_-_var(--arrow)*0.148)_42.62%,calc(100%_-_var(--arrow)*0.092)_47.38%,calc(100%_-_var(--arrow)*0.092)_52.62%,calc(100%_-_var(--arrow)*0.148)_57.38%,calc(100%_-_var(--arrow)*0.926)_96.27%,calc(100%_-_var(--arrow)*1.01)_99.02%,calc(100%_-_var(--arrow)*1.113)_100%,calc(var(--notch)*0.167)_100%,calc(var(--notch)*0.111)_94.45%,calc(var(--notch)*0.852)_57.38%,calc(var(--notch)*0.908)_52.62%,calc(var(--notch)*0.908)_47.38%,calc(var(--notch)*0.852)_42.62%,calc(var(--notch)*0.111)_5.55%)] rtl:[clip-path:polygon(calc(100%_-_var(--notch)*0.167)_0,calc(var(--arrow)*1.113)_0,calc(var(--arrow)*1.01)_0.98%,calc(var(--arrow)*0.926)_3.73%,calc(var(--arrow)*0.148)_42.62%,calc(var(--arrow)*0.092)_47.38%,calc(var(--arrow)*0.092)_52.62%,calc(var(--arrow)*0.148)_57.38%,calc(var(--arrow)*0.926)_96.27%,calc(var(--arrow)*1.01)_99.02%,calc(var(--arrow)*1.113)_100%,calc(100%_-_var(--notch)*0.167)_100%,calc(100%_-_var(--notch)*0.111)_94.45%,calc(100%_-_var(--notch)*0.852)_57.38%,calc(100%_-_var(--notch)*0.908)_52.62%,calc(100%_-_var(--notch)*0.908)_47.38%,calc(100%_-_var(--notch)*0.852)_42.62%,calc(100%_-_var(--notch)*0.111)_5.55%)]", "after:bg-input/40 not-data-[state=active]:hover:after:bg-input/60 data-[state=completed]:after:bg-input/50 pointer-events-auto h-9 gap-1.5 ps-6.5 pe-6 group-first/step:ps-3 group-last/step:pe-3 data-[state=active]:text-white data-[state=active]:after:bg-blue-500")>
                            <IconTile variant=IconTileVariant::Frame size=IconTileSize::Xs attr:aria-hidden="true" class="bg-input/30 group-data-[state=completed]/step:bg-input/60 after:border-ring/30 overflow-hidden border-0 text-xs leading-none font-medium [--icon-tile-size:--spacing(5)] group-data-[state=active]/step:bg-white/20 group-data-[state=active]/step:text-blue-500 after:border-[0.5px] after:shadow-sm group-data-[state=active]/step:after:border-blue-500 group-data-[state=active]/step:after:bg-white">
                                "3"
                            </IconTile>
                            <StepperTitle class="whitespace-nowrap @max-4xl:not-data-[state=active]:sr-only @max-sm:sr-only">
                                "Qualify"
                            </StepperTitle>
                            {move || (3 < current.get()).then(|| view! {
                                    <span class="sr-only">", completed"</span>
                            })}
                        </StepperTrigger>
                    </StepperItem>
                    <StepperItem step=4 class="pointer-events-none not-last:flex-none has-focus-visible:z-10 has-focus-visible:[filter:drop-shadow(1.5px_0_var(--color-ring))_drop-shadow(-1.5px_0_var(--color-ring))_drop-shadow(0_1.5px_var(--color-ring))_drop-shadow(0_-1.5px_var(--color-ring))]">
                        <StepperTrigger class=cn!("relative isolate bg-background after:absolute after:inset-0 after:-z-10 after:rounded-[inherit] -ms-3.5 rounded-none [--arrow:--spacing(4)] [--notch:--spacing(4)] group-first/step:ms-0 group-first/step:rounded-s-[calc(var(--radius-sm)-2px)] group-first/step:[--notch:0px] group-last/step:rounded-e-[calc(var(--radius-sm)-2px)] group-last/step:[--arrow:0px] [clip-path:polygon(calc(var(--notch)*0.167)_0,calc(100%_-_var(--arrow)*1.113)_0,calc(100%_-_var(--arrow)*1.01)_0.98%,calc(100%_-_var(--arrow)*0.926)_3.73%,calc(100%_-_var(--arrow)*0.148)_42.62%,calc(100%_-_var(--arrow)*0.092)_47.38%,calc(100%_-_var(--arrow)*0.092)_52.62%,calc(100%_-_var(--arrow)*0.148)_57.38%,calc(100%_-_var(--arrow)*0.926)_96.27%,calc(100%_-_var(--arrow)*1.01)_99.02%,calc(100%_-_var(--arrow)*1.113)_100%,calc(var(--notch)*0.167)_100%,calc(var(--notch)*0.111)_94.45%,calc(var(--notch)*0.852)_57.38%,calc(var(--notch)*0.908)_52.62%,calc(var(--notch)*0.908)_47.38%,calc(var(--notch)*0.852)_42.62%,calc(var(--notch)*0.111)_5.55%)] rtl:[clip-path:polygon(calc(100%_-_var(--notch)*0.167)_0,calc(var(--arrow)*1.113)_0,calc(var(--arrow)*1.01)_0.98%,calc(var(--arrow)*0.926)_3.73%,calc(var(--arrow)*0.148)_42.62%,calc(var(--arrow)*0.092)_47.38%,calc(var(--arrow)*0.092)_52.62%,calc(var(--arrow)*0.148)_57.38%,calc(var(--arrow)*0.926)_96.27%,calc(var(--arrow)*1.01)_99.02%,calc(var(--arrow)*1.113)_100%,calc(100%_-_var(--notch)*0.167)_100%,calc(100%_-_var(--notch)*0.111)_94.45%,calc(100%_-_var(--notch)*0.852)_57.38%,calc(100%_-_var(--notch)*0.908)_52.62%,calc(100%_-_var(--notch)*0.908)_47.38%,calc(100%_-_var(--notch)*0.852)_42.62%,calc(100%_-_var(--notch)*0.111)_5.55%)]", "after:bg-input/40 not-data-[state=active]:hover:after:bg-input/60 data-[state=completed]:after:bg-input/50 pointer-events-auto h-9 gap-1.5 ps-6.5 pe-6 group-first/step:ps-3 group-last/step:pe-3 data-[state=active]:text-white data-[state=active]:after:bg-blue-500")>
                            <IconTile variant=IconTileVariant::Frame size=IconTileSize::Xs attr:aria-hidden="true" class="bg-input/30 group-data-[state=completed]/step:bg-input/60 after:border-ring/30 overflow-hidden border-0 text-xs leading-none font-medium [--icon-tile-size:--spacing(5)] group-data-[state=active]/step:bg-white/20 group-data-[state=active]/step:text-blue-500 after:border-[0.5px] after:shadow-sm group-data-[state=active]/step:after:border-blue-500 group-data-[state=active]/step:after:bg-white">
                                "4"
                            </IconTile>
                            <StepperTitle class="whitespace-nowrap @max-4xl:not-data-[state=active]:sr-only @max-sm:sr-only">
                                "Discovery"
                            </StepperTitle>
                            {move || (4 < current.get()).then(|| view! {
                                    <span class="sr-only">", completed"</span>
                            })}
                        </StepperTrigger>
                    </StepperItem>
                    <StepperItem step=5 class="pointer-events-none not-last:flex-none has-focus-visible:z-10 has-focus-visible:[filter:drop-shadow(1.5px_0_var(--color-ring))_drop-shadow(-1.5px_0_var(--color-ring))_drop-shadow(0_1.5px_var(--color-ring))_drop-shadow(0_-1.5px_var(--color-ring))]">
                        <StepperTrigger class=cn!("relative isolate bg-background after:absolute after:inset-0 after:-z-10 after:rounded-[inherit] -ms-3.5 rounded-none [--arrow:--spacing(4)] [--notch:--spacing(4)] group-first/step:ms-0 group-first/step:rounded-s-[calc(var(--radius-sm)-2px)] group-first/step:[--notch:0px] group-last/step:rounded-e-[calc(var(--radius-sm)-2px)] group-last/step:[--arrow:0px] [clip-path:polygon(calc(var(--notch)*0.167)_0,calc(100%_-_var(--arrow)*1.113)_0,calc(100%_-_var(--arrow)*1.01)_0.98%,calc(100%_-_var(--arrow)*0.926)_3.73%,calc(100%_-_var(--arrow)*0.148)_42.62%,calc(100%_-_var(--arrow)*0.092)_47.38%,calc(100%_-_var(--arrow)*0.092)_52.62%,calc(100%_-_var(--arrow)*0.148)_57.38%,calc(100%_-_var(--arrow)*0.926)_96.27%,calc(100%_-_var(--arrow)*1.01)_99.02%,calc(100%_-_var(--arrow)*1.113)_100%,calc(var(--notch)*0.167)_100%,calc(var(--notch)*0.111)_94.45%,calc(var(--notch)*0.852)_57.38%,calc(var(--notch)*0.908)_52.62%,calc(var(--notch)*0.908)_47.38%,calc(var(--notch)*0.852)_42.62%,calc(var(--notch)*0.111)_5.55%)] rtl:[clip-path:polygon(calc(100%_-_var(--notch)*0.167)_0,calc(var(--arrow)*1.113)_0,calc(var(--arrow)*1.01)_0.98%,calc(var(--arrow)*0.926)_3.73%,calc(var(--arrow)*0.148)_42.62%,calc(var(--arrow)*0.092)_47.38%,calc(var(--arrow)*0.092)_52.62%,calc(var(--arrow)*0.148)_57.38%,calc(var(--arrow)*0.926)_96.27%,calc(var(--arrow)*1.01)_99.02%,calc(var(--arrow)*1.113)_100%,calc(100%_-_var(--notch)*0.167)_100%,calc(100%_-_var(--notch)*0.111)_94.45%,calc(100%_-_var(--notch)*0.852)_57.38%,calc(100%_-_var(--notch)*0.908)_52.62%,calc(100%_-_var(--notch)*0.908)_47.38%,calc(100%_-_var(--notch)*0.852)_42.62%,calc(100%_-_var(--notch)*0.111)_5.55%)]", "after:bg-input/40 not-data-[state=active]:hover:after:bg-input/60 data-[state=completed]:after:bg-input/50 pointer-events-auto h-9 gap-1.5 ps-6.5 pe-6 group-first/step:ps-3 group-last/step:pe-3 data-[state=active]:text-white data-[state=active]:after:bg-blue-500")>
                            <IconTile variant=IconTileVariant::Frame size=IconTileSize::Xs attr:aria-hidden="true" class="bg-input/30 group-data-[state=completed]/step:bg-input/60 after:border-ring/30 overflow-hidden border-0 text-xs leading-none font-medium [--icon-tile-size:--spacing(5)] group-data-[state=active]/step:bg-white/20 group-data-[state=active]/step:text-blue-500 after:border-[0.5px] after:shadow-sm group-data-[state=active]/step:after:border-blue-500 group-data-[state=active]/step:after:bg-white">
                                "5"
                            </IconTile>
                            <StepperTitle class="whitespace-nowrap @max-4xl:not-data-[state=active]:sr-only @max-sm:sr-only">
                                "Proposal"
                            </StepperTitle>
                            {move || (5 < current.get()).then(|| view! {
                                    <span class="sr-only">", completed"</span>
                            })}
                        </StepperTrigger>
                    </StepperItem>
                    <StepperItem step=6 class="pointer-events-none not-last:flex-none has-focus-visible:z-10 has-focus-visible:[filter:drop-shadow(1.5px_0_var(--color-ring))_drop-shadow(-1.5px_0_var(--color-ring))_drop-shadow(0_1.5px_var(--color-ring))_drop-shadow(0_-1.5px_var(--color-ring))]">
                        <StepperTrigger class=cn!("relative isolate bg-background after:absolute after:inset-0 after:-z-10 after:rounded-[inherit] -ms-3.5 rounded-none [--arrow:--spacing(4)] [--notch:--spacing(4)] group-first/step:ms-0 group-first/step:rounded-s-[calc(var(--radius-sm)-2px)] group-first/step:[--notch:0px] group-last/step:rounded-e-[calc(var(--radius-sm)-2px)] group-last/step:[--arrow:0px] [clip-path:polygon(calc(var(--notch)*0.167)_0,calc(100%_-_var(--arrow)*1.113)_0,calc(100%_-_var(--arrow)*1.01)_0.98%,calc(100%_-_var(--arrow)*0.926)_3.73%,calc(100%_-_var(--arrow)*0.148)_42.62%,calc(100%_-_var(--arrow)*0.092)_47.38%,calc(100%_-_var(--arrow)*0.092)_52.62%,calc(100%_-_var(--arrow)*0.148)_57.38%,calc(100%_-_var(--arrow)*0.926)_96.27%,calc(100%_-_var(--arrow)*1.01)_99.02%,calc(100%_-_var(--arrow)*1.113)_100%,calc(var(--notch)*0.167)_100%,calc(var(--notch)*0.111)_94.45%,calc(var(--notch)*0.852)_57.38%,calc(var(--notch)*0.908)_52.62%,calc(var(--notch)*0.908)_47.38%,calc(var(--notch)*0.852)_42.62%,calc(var(--notch)*0.111)_5.55%)] rtl:[clip-path:polygon(calc(100%_-_var(--notch)*0.167)_0,calc(var(--arrow)*1.113)_0,calc(var(--arrow)*1.01)_0.98%,calc(var(--arrow)*0.926)_3.73%,calc(var(--arrow)*0.148)_42.62%,calc(var(--arrow)*0.092)_47.38%,calc(var(--arrow)*0.092)_52.62%,calc(var(--arrow)*0.148)_57.38%,calc(var(--arrow)*0.926)_96.27%,calc(var(--arrow)*1.01)_99.02%,calc(var(--arrow)*1.113)_100%,calc(100%_-_var(--notch)*0.167)_100%,calc(100%_-_var(--notch)*0.111)_94.45%,calc(100%_-_var(--notch)*0.852)_57.38%,calc(100%_-_var(--notch)*0.908)_52.62%,calc(100%_-_var(--notch)*0.908)_47.38%,calc(100%_-_var(--notch)*0.852)_42.62%,calc(100%_-_var(--notch)*0.111)_5.55%)]", "after:bg-input/40 not-data-[state=active]:hover:after:bg-input/60 data-[state=completed]:after:bg-input/50 pointer-events-auto h-9 gap-1.5 ps-6.5 pe-6 group-first/step:ps-3 group-last/step:pe-3 data-[state=active]:text-white data-[state=active]:after:bg-blue-500")>
                            <IconTile variant=IconTileVariant::Frame size=IconTileSize::Xs attr:aria-hidden="true" class="bg-input/30 group-data-[state=completed]/step:bg-input/60 after:border-ring/30 overflow-hidden border-0 text-xs leading-none font-medium [--icon-tile-size:--spacing(5)] group-data-[state=active]/step:bg-white/20 group-data-[state=active]/step:text-blue-500 after:border-[0.5px] after:shadow-sm group-data-[state=active]/step:after:border-blue-500 group-data-[state=active]/step:after:bg-white">
                                "6"
                            </IconTile>
                            <StepperTitle class="whitespace-nowrap @max-4xl:not-data-[state=active]:sr-only @max-sm:sr-only">
                                "Negotiation"
                            </StepperTitle>
                            {move || (6 < current.get()).then(|| view! {
                                    <span class="sr-only">", completed"</span>
                            })}
                        </StepperTrigger>
                    </StepperItem>
                    <StepperItem step=7 class="pointer-events-none not-last:flex-none has-focus-visible:z-10 has-focus-visible:[filter:drop-shadow(1.5px_0_var(--color-ring))_drop-shadow(-1.5px_0_var(--color-ring))_drop-shadow(0_1.5px_var(--color-ring))_drop-shadow(0_-1.5px_var(--color-ring))]">
                        <StepperTrigger tabindex=Signal::derive(move || if current.get() > 7 { Some(0) } else { None }) class=cn!("relative isolate bg-background after:absolute after:inset-0 after:-z-10 after:rounded-[inherit] -ms-3.5 rounded-none [--arrow:--spacing(4)] [--notch:--spacing(4)] group-first/step:ms-0 group-first/step:rounded-s-[calc(var(--radius-sm)-2px)] group-first/step:[--notch:0px] group-last/step:rounded-e-[calc(var(--radius-sm)-2px)] group-last/step:[--arrow:0px] [clip-path:polygon(calc(var(--notch)*0.167)_0,calc(100%_-_var(--arrow)*1.113)_0,calc(100%_-_var(--arrow)*1.01)_0.98%,calc(100%_-_var(--arrow)*0.926)_3.73%,calc(100%_-_var(--arrow)*0.148)_42.62%,calc(100%_-_var(--arrow)*0.092)_47.38%,calc(100%_-_var(--arrow)*0.092)_52.62%,calc(100%_-_var(--arrow)*0.148)_57.38%,calc(100%_-_var(--arrow)*0.926)_96.27%,calc(100%_-_var(--arrow)*1.01)_99.02%,calc(100%_-_var(--arrow)*1.113)_100%,calc(var(--notch)*0.167)_100%,calc(var(--notch)*0.111)_94.45%,calc(var(--notch)*0.852)_57.38%,calc(var(--notch)*0.908)_52.62%,calc(var(--notch)*0.908)_47.38%,calc(var(--notch)*0.852)_42.62%,calc(var(--notch)*0.111)_5.55%)] rtl:[clip-path:polygon(calc(100%_-_var(--notch)*0.167)_0,calc(var(--arrow)*1.113)_0,calc(var(--arrow)*1.01)_0.98%,calc(var(--arrow)*0.926)_3.73%,calc(var(--arrow)*0.148)_42.62%,calc(var(--arrow)*0.092)_47.38%,calc(var(--arrow)*0.092)_52.62%,calc(var(--arrow)*0.148)_57.38%,calc(var(--arrow)*0.926)_96.27%,calc(var(--arrow)*1.01)_99.02%,calc(var(--arrow)*1.113)_100%,calc(100%_-_var(--notch)*0.167)_100%,calc(100%_-_var(--notch)*0.111)_94.45%,calc(100%_-_var(--notch)*0.852)_57.38%,calc(100%_-_var(--notch)*0.908)_52.62%,calc(100%_-_var(--notch)*0.908)_47.38%,calc(100%_-_var(--notch)*0.852)_42.62%,calc(100%_-_var(--notch)*0.111)_5.55%)]", "after:bg-input/40 not-data-[state=active]:hover:after:bg-input/60 data-[state=completed]:after:bg-input/50 pointer-events-auto h-9 gap-1.5 ps-6.5 pe-6 group-first/step:ps-3 group-last/step:pe-3 data-[state=active]:text-white data-[state=active]:after:bg-blue-500")>
                            <IconTile variant=IconTileVariant::Frame size=IconTileSize::Xs attr:aria-hidden="true" class="bg-input/30 group-data-[state=completed]/step:bg-input/60 after:border-ring/30 overflow-hidden border-0 text-xs leading-none font-medium [--icon-tile-size:--spacing(5)] group-data-[state=active]/step:bg-white/20 group-data-[state=active]/step:text-blue-500 after:border-[0.5px] after:shadow-sm group-data-[state=active]/step:after:border-blue-500 group-data-[state=active]/step:after:bg-white">
                                "7"
                            </IconTile>
                            <StepperTitle class="whitespace-nowrap @max-4xl:not-data-[state=active]:sr-only @max-sm:sr-only">
                                "Approval"
                            </StepperTitle>
                            {move || (7 < current.get()).then(|| view! {
                                    <span class="sr-only">", completed"</span>
                            })}
                        </StepperTrigger>
                    </StepperItem>
                </StepperNav>
            </div>
            <StepperPanel class="text-center">
                <StepperContent value=1>
                    <p class="text-muted-foreground text-xs">
                        "Stage "
                        {"1"}
                        {" of "}
                        {"7"}
                    </p>
                    <p class="text-sm font-medium">"Lead"</p>
                    <p class="text-muted-foreground text-sm">
                        "Inbound request from the pricing page, assigned to a rep."
                    </p>
                </StepperContent>
                <StepperContent value=2>
                    <p class="text-muted-foreground text-xs">
                        "Stage "
                        {"2"}
                        {" of "}
                        {"7"}
                    </p>
                    <p class="text-sm font-medium">"Contact"</p>
                    <p class="text-muted-foreground text-sm">
                        "First call with the buyer to walk through the product."
                    </p>
                </StepperContent>
                <StepperContent value=3>
                    <p class="text-muted-foreground text-xs">
                        "Stage "
                        {"3"}
                        {" of "}
                        {"7"}
                    </p>
                    <p class="text-sm font-medium">"Qualify"</p>
                    <p class="text-muted-foreground text-sm">
                        "Confirm the budget, the decision makers and the timeline."
                    </p>
                </StepperContent>
                <StepperContent value=4>
                    <p class="text-muted-foreground text-xs">
                        "Stage "
                        {"4"}
                        {" of "}
                        {"7"}
                    </p>
                    <p class="text-sm font-medium">"Discovery"</p>
                    <p class="text-muted-foreground text-sm">
                        "Map the current workflow and what success looks like."
                    </p>
                </StepperContent>
                <StepperContent value=5>
                    <p class="text-muted-foreground text-xs">
                        "Stage "
                        {"5"}
                        {" of "}
                        {"7"}
                    </p>
                    <p class="text-sm font-medium">"Proposal"</p>
                    <p class="text-muted-foreground text-sm">
                        "Send pricing for 120 seats on a 3-year plan."
                    </p>
                </StepperContent>
                <StepperContent value=6>
                    <p class="text-muted-foreground text-xs">
                        "Stage "
                        {"6"}
                        {" of "}
                        {"7"}
                    </p>
                    <p class="text-sm font-medium">"Negotiation"</p>
                    <p class="text-muted-foreground text-sm">
                        "Agree on terms and the volume discount with procurement."
                    </p>
                </StepperContent>
                <StepperContent value=7>
                    <p class="text-muted-foreground text-xs">
                        "Stage "
                        {"7"}
                        {" of "}
                        {"7"}
                    </p>
                    <p class="text-sm font-medium">"Approval"</p>
                    <p class="text-muted-foreground text-sm">
                        "Final sign-off from finance before the contract goes out."
                    </p>
                </StepperContent>
                <StepperContent value=8>
                    <p class="text-muted-foreground text-xs">
                        "All "
                        {"7"}
                        {" stages done"}
                    </p>
                    <p class="text-sm font-medium">"Deal approved"</p>
                    <p class="text-muted-foreground text-sm">
                        "Every stage is cleared and the contract is ready to sign."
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
