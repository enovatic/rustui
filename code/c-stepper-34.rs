use leptos::html;
use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

/// Titre et description de chaque étape.
const STEPS: [(&str, &str); 6] = [
    ("Intake", "Brief, scope and deadline logged from the request."),
    ("Structure", "Sections outlined, each with a named owner."),
    ("Draft", "A first pass of every section is shared."),
    ("Internal check", "Legal and finance are reviewing pricing and terms."),
    ("Negotiate", "Open terms settled with the client's procurement."),
    ("Package", "Final proposal exported, signed and sent."),
];
const LAST: i32 = STEPS.len() as i32;

/// Flèche découpée dans sa boîte : `--notch` entre dans le bord de départ, `--arrow` sort du bord d'arrivée, et
/// `--stretch` agrandit les deux pour une copie plus haute aux bords parallèles.
#[component]
fn Chevron(#[prop(into)] class: String, #[prop(optional)] children: Option<Children>) -> impl IntoView {
    const SHAPE: &str = "absolute -z-10 [--a:calc(var(--arrow)*var(--stretch,1))] [--n:calc(var(--notch)*var(--stretch,1))] [clip-path:polygon(calc(var(--n)*0.28)_0,calc(100%_-_var(--a)*1.268)_0,calc(100%_-_var(--a)*1.032)_calc(var(--a)*0.059),calc(100%_-_var(--a)*0.852)_calc(var(--a)*0.223),calc(100%_-_var(--a)*0.185)_calc(50%_-_var(--a)*0.277),calc(100%_-_var(--a)*0.101)_50%,calc(100%_-_var(--a)*0.185)_calc(50%_+_var(--a)*0.277),calc(100%_-_var(--a)*0.852)_calc(100%_-_var(--a)*0.223),calc(100%_-_var(--a)*1.032)_calc(100%_-_var(--a)*0.059),calc(100%_-_var(--a)*1.268)_100%,calc(var(--n)*0.28)_100%,calc(var(--n)*0.148)_calc(100%_-_var(--n)*0.079),calc(var(--n)*0.155)_calc(100%_-_var(--n)*0.233),calc(var(--n)*0.815)_calc(50%_+_var(--n)*0.277),calc(var(--n)*0.899)_50%,calc(var(--n)*0.815)_calc(50%_-_var(--n)*0.277),calc(var(--n)*0.155)_calc(var(--n)*0.233),calc(var(--n)*0.148)_calc(var(--n)*0.079))] rtl:-scale-x-100";
    view! {
        <span aria-hidden="true" class=cn!(SHAPE, class)>
            {children.map(|children| children())}
        </span>
    }
}

/// Bords de la flèche, tracés à 2 px sur la ligne de découpe, qui n'en garde que le pixel intérieur.
const NOTCH: &str = r#"<path d="M12 0H2.24C1.28 0 .71 1.07 1.24 1.87L6.52 9.78C7.42 11.12 7.42 12.88 6.52 14.22L1.24 22.13C.71 22.93 1.28 24 2.24 24H12"></path>"#;
const ARROW: &str = r#"<path d="M0 0H1.86C3.2 0 4.45.67 5.19 1.78L10.52 9.78C11.42 11.12 11.42 12.88 10.52 14.22L5.19 22.22C4.45 23.33 3.2 24 1.86 24H0"></path>"#;

#[component]
fn Edge(path: &'static str, #[prop(into)] class: String) -> impl IntoView {
    view! {
        <svg
            viewBox="0 0 12 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            class=cn!("absolute -top-px h-[calc(100%+2px)] w-3 overflow-visible", class)
            inner_html=path
        ></svg>
    }
}

#[component]
pub fn CStepper34() -> impl IntoView {
    let current = RwSignal::new(4);
    // Au-delà de la dernière étape, toutes sont terminées et aucun onglet n'est choisi.
    let is_all_done = move || current.get() > LAST;
    let (previous_ref, next_ref) = (NodeRef::<html::Button>::new(), NodeRef::<html::Button>::new());
    let row_ref = NodeRef::<html::Div>::new();
    keep_tab_in_view(row_ref, current);
    let go_to = move |step: i32| {
        // Le bouton cliqué se désactive à chaque bout : le focus passe à l'autre, que ce pas vient de réactiver.
        current.set(step);
        let partner = match step {
            1 => next_ref,
            step if step > LAST => previous_ref,
            _ => return,
        };
        if let Some(button) = partner.get_untracked() {
            let _ = button.focus();
        }
    };
    let indicators = StepIndicators::default()
        .completed(|| view! { <Icon icon=lucide::CHECK_ICON class="size-3.5" /> })
        .inactive(|| view! { <Icon icon=lucide::CIRCLE_DASHED_ICON class="size-3.5" /> })
        .loading(|| view! { <Icon icon=lucide::LOADER_CIRCLE_ICON class="size-3.5 motion-safe:animate-spin" /> });
    let tab = move |(step, (title, _)): (i32, (&'static str, &'static str))| {
        let tabindex = Signal::derive(move || (step == LAST && is_all_done()).then_some(0));
        view! {
            // L'état de chargement ne se voit que sur l'étape en cours : toutes le portent, et il la suit.
            <StepperItem
                step=step
                loading=true
                class="flex-1 @max-3xl:not-data-[state=active]:flex-none @max-sm:not-data-[state=active]:flex-1"
            >
                <StepperTrigger
                    tabindex=tabindex
                    class="text-muted-foreground data-[state=completed]:text-success-foreground dark:data-[state=completed]:text-success relative isolate h-6 flex-1 gap-1.5 ps-1.5 pe-4 [--arrow:--spacing(2)] [--notch:--spacing(2)] group-first/step:ps-2 group-first/step:[--notch:0px] group-last/step:pe-2.5 group-last/step:[--arrow:0px] focus-visible:ring-0 data-[state=active]:text-blue-900 dark:data-[state=active]:text-blue-400"
                >
                    <Chevron class="bg-ring/50 -inset-y-0.5 -start-[calc(var(--notch)*var(--stretch)+--spacing(0.5))] -end-0.5 hidden [--stretch:7/6] group-first/step:rounded-l-[calc(var(--frame-panel-radius)+--spacing(0.5))] group-last/step:rounded-r-[calc(var(--frame-panel-radius)+--spacing(0.5))] in-focus-visible:block" />
                    <Chevron class="bg-background after:bg-input/40 group-data-[state=completed]/step:after:bg-success/10 inset-y-0 -start-(--notch) end-0 group-first/step:rounded-l-(--frame-panel-radius) group-last/step:rounded-r-(--frame-panel-radius) after:absolute after:inset-0 after:rounded-[inherit] group-data-[state=active]/step:after:bg-blue-500/20">
                        <span class="group-data-[state=completed]/step:text-success absolute inset-0 rounded-[inherit] border-y border-current opacity-0 group-first/step:border-l group-last/step:border-r group-data-[state=active]/step:text-blue-500 group-data-[state=active]/step:opacity-10 group-data-[state=completed]/step:opacity-15">
                            <Edge path=NOTCH class="left-0 group-first/step:hidden" />
                            <Edge path=ARROW class="right-0 group-last/step:hidden" />
                        </span>
                    </Chevron>
                    <StepperIndicator class="size-3.5 bg-transparent text-current data-[state=active]:bg-transparent data-[state=active]:text-current data-[state=completed]:bg-transparent data-[state=completed]:text-current" />
                    <StepperTitle class="whitespace-nowrap @max-3xl:not-data-[state=active]:sr-only @max-sm:sr-only">
                        {title}
                    </StepperTitle>
                    {move || (step < current.get()).then(|| view! { <span class="sr-only">", completed"</span> })}
                </StepperTrigger>
            </StepperItem>
        }
    };
    let panel = |(step, (title, description)): (i32, (&'static str, &'static str))| {
        view! {
            <StepperContent value=step>
                <p class="text-muted-foreground text-xs">"Step " {step} " of " {LAST}</p>
                <p class="text-sm font-medium">{title}</p>
                <p class="text-muted-foreground text-sm">{description}</p>
            </StepperContent>
        }
    };
    view! {
        <Stepper
            value=current
            on_value_change=move |next| current.set(next)
            indicators=indicators
            class="flex w-full flex-col items-center gap-6"
            attr:aria-label="Proposal plan"
        >
            <Frame
                variant=FrameVariant::Inverse
                class="border-input/50 @container relative w-full flex-row overflow-x-auto rounded-[min(var(--frame-radius),var(--radius-sm))] [--frame-gap:--spacing(0.5)] [--frame-panel-radius:min(var(--frame-radius),var(--radius-sm)_-_2px)] [--frame-px:--spacing(0.5)] [--frame-py:--spacing(0.5)]"
                {..}
                node_ref=row_ref
            >
                <span class="bg-input/60 text-muted-foreground flex shrink-0 items-center rounded-(--frame-panel-radius) px-1.5 text-xs font-medium whitespace-nowrap uppercase tabular-nums">
                    "Plan " {move || current.get() - 1} "/" {LAST}
                </span>
                <StepperNav class="min-w-max flex-1 gap-0.5">{(1..).zip(STEPS).map(tab).collect_view()}</StepperNav>
            </Frame>
            <StepperPanel class="text-center">
                {(1..).zip(STEPS).map(panel).collect_view()}
                <StepperContent value=LAST + 1>
                    <p class="text-muted-foreground text-xs">"All " {LAST} " steps done"</p>
                    <p class="text-sm font-medium">"Proposal ready"</p>
                    <p class="text-muted-foreground text-sm">"The package is ready to send to the client."</p>
                </StepperContent>
                <div class="mt-3 flex justify-center gap-2">
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        disabled=Signal::derive(move || current.get() == 1)
                        on:click=move |_| go_to(current.get_untracked() - 1)
                        {..}
                        node_ref=previous_ref
                    >
                        "Previous"
                    </Button>
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        disabled=Signal::derive(is_all_done)
                        on:click=move |_| go_to(current.get_untracked() + 1)
                        {..}
                        node_ref=next_ref
                    >
                        "Next"
                    </Button>
                </div>
            </StepperPanel>
        </Stepper>
    }
}
