use leptos::leptos_dom::helpers::IntervalHandle;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, FocusEvent, HtmlElement, PointerEvent};
use rustui::icons::lucide;
use rustui::*;
use std::time::Duration;

enum Extra {
    Plain,
    Tag(BadgeVariant),
    Face(&'static str),
}

struct Detail {
    label: &'static str,
    value: &'static str,
    extra: Extra,
}

struct Stage {
    title: &'static str,
    time: &'static str,
    summary: &'static str,
    details: [Detail; 2],
}

const STAGES: [Stage; 5] = [
    Stage {
        title: "Loaded",
        time: "15:08",
        summary: "Parcels scanned and loaded at depot B23.",
        details: [
            Detail { label: "Depot", value: "B23", extra: Extra::Plain },
            Detail {
                label: "Agent",
                value: "Mark",
                extra: Extra::Face("https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80"),
            },
        ],
    },
    Stage {
        title: "Out",
        time: "15:10",
        summary: "Left the yard through gate A3 on schedule.",
        details: [
            Detail { label: "Gate", value: "A3", extra: Extra::Plain },
            Detail { label: "Status", value: "On time", extra: Extra::Tag(BadgeVariant::SuccessLight) },
        ],
    },
    Stage {
        title: "Transit",
        time: "15:18",
        summary: "On the ring road at 18 km/h, 6 minutes behind plan.",
        details: [
            Detail { label: "Speed", value: "18 km/h", extra: Extra::Plain },
            Detail { label: "Delay", value: "+6 min", extra: Extra::Tag(BadgeVariant::WarningLight) },
        ],
    },
    Stage {
        title: "Delivery",
        time: "15:28",
        summary: "Last of 8 stops, arriving in about 5 minutes.",
        details: [
            Detail { label: "Stop", value: "8/8", extra: Extra::Plain },
            Detail { label: "ETA", value: "5 min", extra: Extra::Tag(BadgeVariant::SuccessLight) },
        ],
    },
    Stage {
        title: "Return",
        time: "15:45",
        summary: "Back to depot B23 to charge, battery at 62%.",
        details: [
            Detail { label: "Depot", value: "B23", extra: Extra::Plain },
            Detail { label: "Battery", value: "62%", extra: Extra::Plain },
        ],
    },
];
const LAST: i32 = STAGES.len() as i32;
const START_STEP: i32 = 4;

/// Width of the fades: a mouse resting this close to a faded edge moves the row that way.
const EDGE: f64 = 40.0;
const BEAT: Duration = Duration::from_millis(600);

/// 4px dots spaced edge to edge, so a connector never shows a clipped one.
const DOTS: &str = "m-0 bg-transparent bg-linear-to-r mask-[radial-gradient(circle_closest-side,#000_90%,transparent)] mask-size-[0.4375rem_0.25rem] mask-repeat-space rtl:bg-linear-to-l group-data-[orientation=horizontal]/stepper-nav:h-1";

/// The ring stays transparent and the dot inside it carries the state color.
fn indicators() -> StepIndicators {
    let pending = |spin| {
        view! {
            <span class="bg-ring/80 flex size-5.5 items-center justify-center rounded-full text-white">
                <Icon
                    icon=lucide::CIRCLE_DASHED_ICON
                    class=if spin { "size-3.5 animate-spin" } else { "size-3.5" }
                />
            </span>
        }
    };
    StepIndicators::default()
        .completed(|| {
            view! {
                <span class="bg-success flex size-5.5 items-center justify-center rounded-full text-white">
                    <Icon icon=lucide::CHECK_ICON class="size-3.5" />
                </span>
            }
        })
        .inactive(move || pending(false))
        .loading(move || pending(true))
}

/// Has no text, so its dashed rule lands on the text baseline of the row.
#[component]
fn Leader() -> impl IntoView {
    view! { <span aria-hidden="true" class="border-ring/30 min-w-2 flex-1 border-b border-dashed" /> }
}

fn value_of(detail: &'static Detail) -> AnyView {
    match detail.extra {
        Extra::Plain => view! {
            <span class="text-muted-foreground text-xs whitespace-nowrap">{detail.value}</span>
        }
        .into_any(),
        Extra::Tag(variant) => view! {
            <Badge variant=variant radius=BadgeRadius::Full>
                {detail.value}
            </Badge>
        }
        .into_any(),
        Extra::Face(src) => view! {
            <Badge variant=BadgeVariant::Outline radius=BadgeRadius::Full class="items-baseline">
                <Avatar class="size-3.5 self-center">
                    <AvatarImage src=src alt="" />
                    <AvatarFallback>{&detail.value[..1]}</AvatarFallback>
                </Avatar>
                {detail.value}
            </Badge>
        }
        .into_any(),
    }
}

fn scroll_to(api: CarouselApi, index: usize) {
    let index = index.min(api.scroll_snap_list().len().saturating_sub(1));
    if reduced_motion() { api.jump_to(index) } else { api.scroll_to(index) }
}

fn reduced_motion() -> bool {
    let query = window().match_media("(prefers-reduced-motion: reduce)");
    query.ok().flatten().is_some_and(|query| query.matches())
}

/// The arrow keys of the stepper move the focus, and the browser scrolls the clipped row to it.
/// Undo that, and bring the stage in through the carousel.
fn follow_focus(api: CarouselApi, ev: &FocusEvent) -> bool {
    let Some(root) = api.root_node() else { return false };
    root.set_scroll_left(0);
    let slide = ev
        .target()
        .and_then(|target| target.dyn_into::<Element>().ok())
        .and_then(|target| target.closest("[data-slot=carousel-item]").ok().flatten())
        .and_then(|slide| slide.dyn_into::<HtmlElement>().ok());
    let Some(slide) = slide else { return false };
    let Some(index) = api.slide_nodes().iter().position(|node| *node == slide) else { return false };
    let (view, slide) = (root.get_bounding_client_rect(), slide.get_bounding_client_rect());
    if slide.left() < view.left() || slide.right() > view.right() {
        scroll_to(api, index);
    }
    false
}

#[component]
pub fn CStepper18() -> impl IntoView {
    let current = RwSignal::new(START_STEP);
    let api = CarouselApi::new();
    // Each edge fades only while there is more row past it.
    let before = Memo::new(move |_| api.can_scroll_prev());
    let after = Memo::new(move |_| api.can_scroll_next());
    let prev = NodeRef::<leptos::html::Button>::new();
    let next = NodeRef::<leptos::html::Button>::new();
    let options = CarouselOptions {
        align: CarouselAlign::Start,
        drag_free: true,
        in_view_threshold: 1.0,
        start_index: START_STEP as usize - 1,
        watch_focus: CarouselWatch::when(follow_focus),
        ..Default::default()
    };

    // Previous and Next live outside the row, so bring the active stage in when it is not fully visible.
    Effect::new(move |_| {
        let stage = current.get() as usize - 1;
        untrack(|| {
            if !api.slides_in_view().contains(&stage) {
                scroll_to(api, stage);
            }
        });
    });

    // Direction the mouse asks for, and the timer that keeps the row moving.
    let hover = StoredValue::new((0, None::<IntervalHandle>));
    let stop = move || {
        if let Some((_, Some(timer))) = hover.try_get_value() {
            timer.clear();
        }
        hover.try_set_value((0, None));
    };
    on_cleanup(stop);
    let advance = move |direction: i32| match (direction < 0, reduced_motion()) {
        (true, _) if !before.get_untracked() => return stop(),
        (false, _) if !after.get_untracked() => return stop(),
        (true, false) => api.scroll_prev(),
        (true, true) => api.jump_prev(),
        (false, false) => api.scroll_next(),
        (false, true) => api.jump_next(),
    };
    let hover_edge = move |direction: i32| {
        if direction == hover.get_value().0 {
            return;
        }
        stop();
        if direction != 0 {
            let timer = set_interval_with_handle(move || advance(direction), BEAT).ok();
            hover.set_value((direction, timer));
            advance(direction);
        }
    };
    let track_mouse = move |ev: PointerEvent| {
        let row = ev.current_target().and_then(|row| row.dyn_into::<Element>().ok());
        let Some(row) = row.filter(|_| ev.pointer_type() == "mouse" && ev.buttons() == 0) else {
            return hover_edge(0);
        };
        let (row, x) = (row.get_bounding_client_rect(), f64::from(ev.client_x()));
        hover_edge(if x < row.left() + EDGE && before.get_untracked() {
            -1
        } else if x > row.right() - EDGE && after.get_untracked() {
            1
        } else {
            0
        });
    };

    // The pressed button disables itself at either end, so focus moves to its partner.
    let go_to = move |step: i32| {
        current.set(step);
        let partner = match step {
            1 => next.get_untracked(),
            step if step > LAST => prev.get_untracked(),
            _ => None,
        };
        if let Some(partner) = partner {
            let _ = partner.focus();
        }
    };

    let stage_item = move |(index, stage): (usize, &'static Stage)| {
        let step = index as i32 + 1;
        let last = step == LAST;
        // One past the last step, no tab is selected: the last one keeps the tab stop.
        let tabindex = Signal::derive(move || (last && current.get() > LAST).then_some(0));
        // A connector greens its end only when the next stage is done too. The last one fades out.
        let connector = Signal::derive(move || {
            if last {
                return cn!(DOTS, "from-ring/80 to-transparent");
            }
            let end = if step + 1 < current.get() { "to-success" } else { "data-[state=completed]:to-ring" };
            cn!(DOTS, "from-ring/80 to-ring/80 data-[state=completed]:from-success to-70%", end)
        });
        let details = stage.details.iter().map(|detail| {
            view! {
                <div class="col-span-2 grid grid-cols-subgrid items-baseline">
                    <dt class="text-xs font-medium">{detail.label}</dt>
                    <dd class="flex items-baseline gap-1">
                        <Leader />
                        {value_of(detail)}
                    </dd>
                </div>
            }
        });
        view! {
            <CarouselItem class=cn!("basis-auto pl-1", if last { "min-w-32 pr-1" } else { "grow" })>
                <StepperItem
                    step=step
                    loading=true
                    class="items-stretch justify-start gap-2 group-data-[orientation=horizontal]/stepper-nav:flex-col"
                >
                    <div class="flex items-center gap-1">
                        <StepperTrigger tabindex=tabindex attr:aria-label=stage.title>
                            <StepperIndicator class="border-ring/80 data-[state=completed]:border-success size-6.5 border bg-transparent data-[state=active]:bg-transparent data-[state=completed]:bg-transparent" />
                        </StepperTrigger>
                        <StepperSeparator class=connector />
                    </div>
                    // The title and the labels share one column, so every leader of a stage starts at the same place.
                    <div class=cn!(
                        "grid grid-cols-[auto_1fr] items-baseline gap-x-1 gap-y-1.5 ps-0.5",
                        if last { "pe-1" } else { "pe-5" }
                    )>
                        <StepperTitle>{stage.title}</StepperTitle>
                        <div class="flex items-baseline gap-1">
                            <Leader />
                            <span class="text-muted-foreground text-xs whitespace-nowrap">{stage.time}</span>
                        </div>
                        <dl class="col-span-2 grid grid-cols-subgrid gap-y-1.5">{details.collect_view()}</dl>
                    </div>
                </StepperItem>
            </CarouselItem>
        }
    };
    let summaries = STAGES.iter().enumerate().map(|(index, stage)| {
        view! {
            <StepperContent value=index as i32 + 1>
                <p class="text-sm font-medium">{stage.title}</p>
                <p class="text-muted-foreground text-sm">{stage.summary}</p>
            </StepperContent>
        }
    });

    view! {
        <Stepper
            value=current
            on_value_change=move |step| current.set(step)
            indicators=indicators()
            class="flex max-w-3xl flex-col gap-6"
            attr:aria-label="Shipment timeline"
        >
            <StepperNav>
                // The stepper has its own roles and arrow keys: the carousel only moves the row.
                <Carousel
                    api=api
                    opts=options
                    bare=true
                    class="-m-1 min-w-0 flex-1 data-next:mask-r-from-[calc(100%-2.5rem)] data-prev:mask-l-from-[calc(100%-2.5rem)]"
                    on:pointermove=track_mouse
                    on:pointerleave=move |_| hover_edge(0)
                    attr:data-prev=move || before.get().then_some("true")
                    attr:data-next=move || after.get().then_some("true")
                >
                    <CarouselContent class="ml-0 py-1">
                        {STAGES.iter().enumerate().map(stage_item).collect_view()}
                    </CarouselContent>
                </Carousel>
            </StepperNav>
            <StepperPanel class="text-center">
                {summaries.collect_view()}
                <StepperContent value=LAST + 1>
                    <p class="text-sm font-medium">"Run complete"</p>
                    <p class="text-muted-foreground text-sm">"Back at depot B23 with every stop delivered."</p>
                </StepperContent>
                <div class="mt-3 flex justify-center gap-2">
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        disabled=Signal::derive(move || current.get() == 1)
                        on:click=move |_| go_to(current.get_untracked() - 1)
                        {..}
                        node_ref=prev
                    >
                        "Previous"
                    </Button>
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        disabled=Signal::derive(move || current.get() > LAST)
                        on:click=move |_| go_to(current.get_untracked() + 1)
                        {..}
                        node_ref=next
                    >
                        "Next"
                    </Button>
                </div>
            </StepperPanel>
        </Stepper>
    }
}
