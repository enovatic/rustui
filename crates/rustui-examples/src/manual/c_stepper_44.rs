use leptos::html;
use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

/// Titre et tâches de chaque phase.
const PHASES: [(&str, &[&str]); 5] = [
    ("Resolution Planning", &["Review Ticket", "Find Root Cause", "Draft Plan"]),
    ("Scope Alignment", &["Confirm Impact", "Agree on Scope", "Assign Owners"]),
    ("Implementation", &["Configure Solution", "Connect Systems", "Apply Changes", "Run Workflow", "Prepare Output"]),
    ("Outcome Verification", &["Run Tests", "Validate Results", "Confirm with Customer"]),
    ("Final Summary", &["Write Summary", "Share Report", "Close Ticket"]),
];
const LAST_PHASE: i32 = PHASES.len() as i32;
const PANEL_ID: &str = "reui-stepper-44-panel";

/// Toutes les tâches dans l'ordre, en couples phase et tâche, puis un dernier arrêt où tout est terminé.
fn sequence() -> Vec<(i32, i32)> {
    let tasks = |(phase, (_, tasks)): (i32, (&str, &[&str]))| (1..).take(tasks.len()).map(move |task| (phase, task));
    (1..).zip(PHASES).flat_map(tasks).chain([(LAST_PHASE + 1, 1)]).collect()
}

fn completed(class: &'static str) -> impl IntoView {
    view! {
        <span class=cn!("border-success bg-success/10 text-success flex items-center justify-center rounded-full border", class)>
            <Icon icon=lucide::CHECK_ICON stroke_width="2.88" class="size-2.5 *:stroke-[2.88]" />
        </span>
    }
}

/// Anneau en tirets, découpé par un masque conique, sur lequel tourne un arc.
fn running(class: &'static str, track: &'static str, arc: &'static str) -> impl IntoView {
    view! {
        <span class=cn!("relative block", class)>
            <span class=cn!("border-ring/60 absolute inset-0 rounded-full border-[1.2px]", track) />
            <span class=cn!(
                "absolute inset-0 rounded-full border-[1.2px] border-blue-500 motion-safe:animate-spin", arc
            ) />
        </span>
    }
}

fn phase_indicators() -> StepIndicators {
    StepIndicators::default()
        .completed(|| completed("size-5"))
        .inactive(|| {
            view! {
                <Icon icon=lucide::CIRCLE_DASHED_ICON stroke_width="1.44" class="text-ring/60 size-5 *:stroke-[1.44]" />
            }
        })
        .loading(|| {
            running(
                "size-5.5",
                "mask-[repeating-conic-gradient(#000_0_16.875deg,transparent_0_22.5deg)]",
                "mask-[conic-gradient(from_-17deg,#000_152deg,transparent_0)]",
            )
        })
}

fn task_indicators() -> StepIndicators {
    StepIndicators::default()
        .completed(|| completed("size-3.5"))
        .inactive(|| view! { <Icon icon=lucide::CIRCLE_DASHED_ICON class="text-ring/60 size-3.5" /> })
        .loading(|| {
            running(
                "size-3.25",
                "mask-[repeating-conic-gradient(#000_0_30deg,transparent_0_40deg)]",
                "mask-[conic-gradient(from_-28deg,#000_140deg,transparent_0)]",
            )
        })
}

// Les rails s'arrêtent à 2 px de chaque pastille, et laissent passer les clics qui visent les boutons dessous.
const PHASE_SEGMENT: &str =
    "bg-input pointer-events-none absolute end-3 w-[1.2px] translate-x-1/2 rounded-full rtl:-translate-x-1/2";
const TASK_SEGMENT: &str =
    "bg-input pointer-events-none absolute end-2.25 w-px translate-x-1/2 rounded-full rtl:-translate-x-1/2";
const INDICATOR: &str = "bg-transparent data-[state=active]:bg-transparent data-[state=completed]:bg-transparent";
const STEP_TITLE: &str = "data-[state=inactive]:text-muted-foreground whitespace-nowrap";

/// Annonce l'état de l'étape qui le contient.
#[component]
fn StepStatus() -> impl IntoView {
    let state = use_step_state();
    let text = move || match state.get() {
        "completed" => Some(", completed"),
        "active" => Some(", in progress"),
        _ => None,
    };
    move || text().map(|text| view! { <span class="sr-only">{text}</span> })
}

/// Tâches d'une phase, dépliées quand la phase est en cours.
#[component]
fn Tasks(phase: i32, current: RwSignal<i32>, task: RwSignal<i32>) -> impl IntoView {
    let (title, tasks) = PHASES[(phase - 1) as usize];
    let count = tasks.len() as i32;
    let is_active = Memo::new(move |_| current.get() == phase);
    // Une phase qui se replie montre ses tâches toutes terminées ou toutes à venir.
    let progress = Signal::derive(move || match current.get() {
        current if current == phase => task.get(),
        current if phase < current => count + 1,
        _ => 0,
    });
    let on_choose = move |next| {
        if is_active.get_untracked() {
            task.set(next);
        }
    };
    let row = move |(step, label): (i32, &'static str)| {
        view! {
            <StepperItem step=step loading=true class="relative items-end">
                {(step > 1).then(|| view! { <span aria-hidden="true" class=cn!(TASK_SEGMENT, "top-0 h-1.5") /> })}
                {(step < count)
                    .then(|| view! { <span aria-hidden="true" class=cn!(TASK_SEGMENT, "top-6 bottom-0") /> })}
                <StepperTrigger
                    id=format!("reui-stepper-44-task-{phase}-{step}")
                    controls=PANEL_ID
                    class="min-h-7.5 gap-1.5 text-end"
                >
                    <StepperTitle class=cn!(STEP_TITLE, "font-normal")>{label}</StepperTitle>
                    <StepStatus />
                    <StepperIndicator class=cn!(INDICATOR, "size-4.5") />
                </StepperTrigger>
            </StepperItem>
        }
    };
    view! {
        <Collapsible open=is_active>
            <CollapsibleContent class="h-(--collapsible-panel-height) overflow-hidden transition-[height] duration-200 ease-out data-ending-style:h-0 data-starting-style:h-0 motion-reduce:transition-none">
                <Stepper
                    value=progress
                    on_value_change=on_choose
                    orientation=Orientation::Vertical
                    indicators=task_indicators()
                    attr:aria-label=format!("{title} tasks")
                >
                    <StepperNav class="ms-1 me-7.5 mt-2 mb-2.5">
                        {(1..).zip(tasks.iter().copied()).map(row).collect_view()}
                    </StepperNav>
                </Stepper>
            </CollapsibleContent>
        </Collapsible>
    }
}

#[component]
pub fn CStepper44() -> impl IntoView {
    let current = RwSignal::new(3);
    let task = RwSignal::new(3);
    let (previous_ref, next_ref) = (NodeRef::<html::Button>::new(), NodeRef::<html::Button>::new());
    let stops = StoredValue::new(sequence());
    let last = stops.with_value(Vec::len) - 1;
    let position = Memo::new(move |_| {
        let stop = (current.get(), task.get());
        stops.with_value(|stops| stops.iter().position(|other| *other == stop)).unwrap_or(0)
    });
    // Rechoisir la phase en cours garde son avancement ; une autre commence à sa première tâche.
    let select_phase = move |next| {
        if next != current.get_untracked() {
            current.set(next);
            task.set(1);
        }
    };
    let go_to = move |next: usize| {
        let (phase, step) = stops.with_value(|stops| stops[next]);
        current.set(phase);
        task.set(step);
        // Le bouton cliqué se désactive à chaque bout : le focus passe à l'autre.
        let partner = match next {
            0 => next_ref,
            next if next == last => previous_ref,
            _ => return,
        };
        if let Some(button) = partner.get_untracked() {
            let _ = button.focus();
        }
    };
    let phase_row = move |(step, (title, _)): (i32, (&'static str, &'static [&'static str]))| {
        let is_active = move || current.get() == step;
        let tabindex = Signal::derive(move || (step == LAST_PHASE && current.get() > LAST_PHASE).then_some(0));
        view! {
            <StepperItem
                step=step
                loading=true
                class="relative min-h-15.25 items-end justify-start last:min-h-0"
            >
                <span
                    aria-hidden="true"
                    class=move || cn!(PHASE_SEGMENT, "top-0", if is_active() { "h-1.25" } else { "h-1.5" })
                />
                <span
                    aria-hidden="true"
                    class=move || cn!(PHASE_SEGMENT, "bottom-0", if is_active() { "top-7.75" } else { "top-7.5" })
                />
                <StepperTrigger
                    tabindex=tabindex
                    id=format!("reui-stepper-44-phase-{step}")
                    controls=PANEL_ID
                    class="gap-2 text-end"
                >
                    <span class="flex flex-col">
                        <StepperTitle class=cn!(STEP_TITLE, "leading-5")>{title}</StepperTitle>
                        <StepperDescription class="text-xs">"Step " {step}</StepperDescription>
                    </span>
                    <StepStatus />
                    <StepperIndicator class=INDICATOR />
                </StepperTrigger>
                <Tasks phase=step current=current task=task />
            </StepperItem>
        }
    };
    let panel = move |(step, (title, tasks)): (i32, (&'static str, &'static [&'static str]))| {
        // La tâche peut changer juste avant la phase : ce contenu disparaît alors, sans titre à montrer.
        let name = move || tasks.get((task.get() - 1) as usize).copied();
        view! {
            <StepperContent value=step>
                <div id=PANEL_ID>
                    <p class="text-muted-foreground text-xs">"Task " {task} " of " {tasks.len()}</p>
                    <p class="text-sm font-medium">{name}</p>
                    <p class="text-muted-foreground text-sm">{title}</p>
                </div>
            </StepperContent>
        }
    };
    view! {
        <Stepper
            value=current
            on_value_change=select_phase
            orientation=Orientation::Vertical
            indicators=phase_indicators()
            class="@container mx-auto max-w-lg"
            attr:aria-label="Ticket resolution"
        >
            <div class="mx-auto flex max-w-60 flex-col gap-6 @md:max-w-none @md:flex-row @md:items-start">
                <StepperNav class="flex @md:w-60 @md:shrink-0">
                    {(1..).zip(PHASES).map(phase_row).collect_view()}
                </StepperNav>
                <Separator attr:aria-hidden="true" class="@md:hidden" />
                <Separator
                    attr:aria-hidden="true"
                    orientation=Orientation::Vertical
                    class="hidden @md:block"
                />
                <div class="flex min-w-0 flex-1 flex-col gap-3 pe-8 text-end @md:pe-0 @md:text-start">
                    <StepperPanel>
                        {(1..).zip(PHASES).map(panel).collect_view()}
                        <StepperContent value=LAST_PHASE + 1>
                            <div id=PANEL_ID>
                                <p class="text-muted-foreground text-xs">"All " {LAST_PHASE} " phases done"</p>
                                <p class="text-sm font-medium">"Ticket resolved"</p>
                                <p class="text-muted-foreground text-sm">"Every task is complete."</p>
                            </div>
                        </StepperContent>
                    </StepperPanel>
                    <div class="flex justify-end gap-2 @md:justify-start">
                        <Button
                            variant=ButtonVariant::Outline
                            size=ButtonSize::Sm
                            disabled=Signal::derive(move || position.get() == 0)
                            on:click=move |_| go_to(position.get_untracked() - 1)
                            {..}
                            node_ref=previous_ref
                        >
                            "Previous"
                        </Button>
                        <Button
                            variant=ButtonVariant::Outline
                            size=ButtonSize::Sm
                            disabled=Signal::derive(move || position.get() == last)
                            on:click=move |_| go_to(position.get_untracked() + 1)
                            {..}
                            node_ref=next_ref
                        >
                            "Next"
                        </Button>
                    </div>
                </div>
            </div>
        </Stepper>
    }
}
