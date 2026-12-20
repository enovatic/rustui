use leptos::html;
use leptos::prelude::*;
use rustui::icons::{IconData, lucide};
use rustui::*;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq)]
enum Action {
    Create,
    Update,
    Destroy,
}

struct ActionText {
    action: Action,
    icon: IconData,
    /// Symbole que terraform affiche devant la ressource.
    symbol: &'static str,
    planned: &'static str,
    counted: &'static str,
    /// Verbe avant, pendant et après.
    verbs: [&'static str; 3],
}

const ACTIONS: [ActionText; 3] = [
    ActionText {
        action: Action::Create,
        icon: lucide::PLUS_ICON,
        symbol: "+",
        planned: "to add",
        counted: "added",
        verbs: ["Create", "Creating", "Created"],
    },
    ActionText {
        action: Action::Update,
        icon: lucide::PENCIL_ICON,
        symbol: "~",
        planned: "to change",
        counted: "changed",
        verbs: ["Update", "Updating", "Updated"],
    },
    ActionText {
        action: Action::Destroy,
        icon: lucide::TRASH2_ICON,
        symbol: "-",
        planned: "to destroy",
        counted: "destroyed",
        verbs: ["Destroy", "Destroying", "Destroyed"],
    },
];

/// Action, adresse de la ressource et précision éventuelle.
const CHANGES: [(Action, &str, Option<&str>); 3] = [
    (Action::Create, "aws_sqs_queue.invoices", None),
    (Action::Update, "aws_lambda_function.invoices", Some("+512 MB")),
    (Action::Destroy, "aws_sqs_queue.invoices_v1", None),
];

/// Une partie par action présente dans le plan.
fn count(part: impl Fn(&ActionText, usize) -> String, separator: &str) -> String {
    let total = |text: &ActionText| CHANGES.iter().filter(|(action, ..)| *action == text.action).count();
    let parts: Vec<_> =
        ACTIONS.iter().map(|text| (text, total(text))).filter(|(_, n)| *n > 0).map(|(text, n)| part(text, n)).collect();
    parts.join(separator)
}

/// « 1 to add, 1 to change, 1 to destroy », le résumé que terraform affiche.
fn count_line(is_done: bool) -> String {
    count(|text, n| format!("{n} {}", if is_done { text.counted } else { text.planned }), ", ")
}

#[derive(Clone, Copy, PartialEq)]
enum Phase {
    Review,
    Applying,
    Applied,
    Denied,
}

#[component]
pub fn CTrace5() -> impl IntoView {
    let phase = RwSignal::new(Phase::Review);
    let applied = RwSignal::new(0);
    let status_ref = NodeRef::<html::P>::new();
    let apply_ref = NodeRef::<html::Button>::new();
    Effect::new(move |_| {
        let next = applied.get() + 1;
        if phase.get() != Phase::Applying {
            return;
        }
        let advance = move || {
            applied.set(next);
            if next == CHANGES.len() {
                phase.set(Phase::Applied);
            }
        };
        if let Ok(timer) = set_timeout_with_handle(advance, Duration::from_millis(900)) {
            on_cleanup(move || timer.clear());
        }
    });
    // La question disparaît avec la réponse : le focus passe à la ligne qui en dit l'effet.
    let answer = move |next| {
        phase.set(next);
        request_animation_frame(move || {
            if let Some(status) = status_ref.get_untracked() {
                let _ = status.focus();
            }
        });
    };
    let plan_again = move |_| {
        applied.set(0);
        phase.set(Phase::Review);
        request_animation_frame(move || {
            if let Some(button) = apply_ref.get_untracked() {
                let _ = button.focus();
            }
        });
    };
    let total = CHANGES.len();
    let summary = move || match phase.get() {
        Phase::Review => format!("Planned {total} changes"),
        Phase::Applying => format!("Applying {total} changes"),
        Phase::Applied => format!("Applied {total} changes"),
        Phase::Denied => format!("Planned {total} changes, apply denied"),
    };
    let is_applying = move || phase.get() == Phase::Applying;
    let row = move |(index, (action, address, detail)): (usize, (Action, &'static str, Option<&'static str>))| {
        let text = ACTIONS.iter().find(|text| text.action == action).expect("toutes les actions ont leur texte");
        let (icon, verbs) = (text.icon, text.verbs);
        // 0 : à venir, 1 : en cours, 2 : faite.
        let state = move || match applied.get() {
            applied if index < applied => 2,
            applied if index == applied && is_applying() => 1,
            _ => 0,
        };
        let status =
            Signal::derive(move || [Some(TraceLineStatus::Pending), Some(TraceLineStatus::Running), None][state()]);
        view! {
            <TraceLine status=status>
                <TraceIcon>
                    <Icon icon=icon />
                </TraceIcon>
                <TraceTitle>{move || verbs[state()]} " " <span class="font-mono">{address}</span></TraceTitle>
                {detail.map(|detail| view! { <TraceDescription>{detail}</TraceDescription> })}
            </TraceLine>
        }
    };
    let destroyed = || {
        let all: Vec<_> =
            CHANGES.iter().filter(|(action, ..)| *action == Action::Destroy).map(|(_, address, _)| *address).collect();
        all.join(", ")
    };
    let question = move || {
        view! {
            <Item variant=ItemVariant::Outline size=ItemSize::Sm>
                <ItemContent>
                    <ItemTitle>"Apply " {total} " changes to production?"</ItemTitle>
                    <ItemDescription>"Destroys " {destroyed()} "."</ItemDescription>
                </ItemContent>
                <ItemActions>
                    <Button
                        size=ButtonSize::Sm
                        variant=ButtonVariant::Outline
                        on:click=move |_| answer(Phase::Denied)
                    >
                        "Deny"
                    </Button>
                    <Button size=ButtonSize::Sm on:click=move |_| answer(Phase::Applying) {..} node_ref=apply_ref>
                        "Apply"
                    </Button>
                </ItemActions>
            </Item>
        }
        .into_any()
    };
    let result = move || {
        let text = move || match phase.get() {
            Phase::Applying => format!("Applied {} of {total}", applied.get()),
            Phase::Applied => format!("Apply complete: {}.", count_line(true)),
            _ => "Apply denied. Nothing was changed.".to_string(),
        };
        view! {
            <div class="flex items-center gap-3">
                <Show when=move || !is_applying()>
                    <Button size=ButtonSize::Sm variant=ButtonVariant::Outline on:click=plan_again>
                        "Plan again"
                    </Button>
                </Show>
                <p node_ref=status_ref role="status" tabindex="-1" class="text-muted-foreground text-xs outline-none">
                    {text}
                </p>
            </div>
        }
        .into_any()
    };
    let is_review = Memo::new(move |_| phase.get() == Phase::Review);
    view! {
        <div class="flex w-full max-w-md flex-col gap-4 text-sm">
            <Trace>
                <TraceLine>
                    <TraceIcon>
                        <Icon icon=lucide::REFRESH_CW_ICON />
                    </TraceIcon>
                    <TraceTitle>"Refreshed state for 42 resources"</TraceTitle>
                    <TraceDescription>"11s"</TraceDescription>
                </TraceLine>
                <TraceCollapsible default_open=true>
                    <TraceCollapsibleTrigger>
                        <TraceLine status=Signal::derive(move || is_applying().then_some(TraceLineStatus::Running))>
                            <TraceIcon>
                                <Icon icon=lucide::LIST_CHECKS_ICON />
                            </TraceIcon>
                            <TraceTitle>{summary}</TraceTitle>
                            // Les symboles de terraform gardent la ligne courte ; un lecteur d'écran entend les mots.
                            <TraceDescription>
                                <span aria-hidden="true">{count(|text, n| format!("{}{n}", text.symbol), " ")}</span>
                                <span class="sr-only">{move || count_line(phase.get() == Phase::Applied)}</span>
                            </TraceDescription>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>
                        <Trace>{CHANGES.into_iter().enumerate().map(row).collect_view()}</Trace>
                    </TraceCollapsibleContent>
                </TraceCollapsible>
            </Trace>
            {move || if is_review.get() { question() } else { result() }}
        </div>
    }
}
