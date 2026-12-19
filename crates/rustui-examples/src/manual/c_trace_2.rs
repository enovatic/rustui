use leptos::prelude::*;
use rustui::icons::{IconData, lucide};
use rustui::*;
use std::collections::HashMap;
use std::time::Duration;

struct Step {
    icon: IconData,
    /// Intitulé pendant l'étape, une fois finie, et si elle a été arrêtée.
    running: &'static str,
    done: &'static str,
    stopped: &'static str,
    description: Option<&'static str>,
    ms: u64,
    detail: Detail,
}

enum Detail {
    /// Arrive par petits morceaux.
    Text(&'static str),
    Code {
        code: &'static str,
        language: &'static str,
        added: &'static [usize],
        removed: &'static [usize],
        errors: &'static [usize],
    },
}

static STEPS: [Step; 4] = [
    Step {
        icon: lucide::BRAIN_ICON,
        running: "Thinking",
        done: "Thought for 4s",
        stopped: "Stopped while thinking",
        description: None,
        ms: 600,
        detail: Detail::Text("A 502 means the function crashed or timed out. The logs will say which."),
    },
    Step {
        icon: lucide::SCROLL_TEXT_ICON,
        running: "Searching logs for POST /api/checkout",
        done: "Searched logs for POST /api/checkout",
        stopped: "Stopped searching logs",
        description: Some("38 errors"),
        ms: 1600,
        detail: Detail::Code {
            code: "14:02:11 POST /api/checkout 200 412ms
14:02:19 POST /api/checkout 502 10.0s
14:02:19 Task timed out after 10s",
            language: "bash",
            added: &[],
            removed: &[],
            errors: &[2, 3],
        },
    },
    Step {
        icon: lucide::PENCIL_ICON,
        running: "Editing app/api/checkout/route.ts",
        done: "Edited app/api/checkout/route.ts",
        stopped: "Stopped editing app/api/checkout/route.ts",
        description: Some("+3 -1"),
        ms: 1800,
        detail: Detail::Code {
            code: "const rates = await shipping.quote(cart)
const rates = await shipping.quote(cart, {
  signal: AbortSignal.timeout(3000),
})",
            language: "typescript",
            added: &[2, 3, 4],
            removed: &[1],
            errors: &[],
        },
    },
    Step {
        icon: lucide::TERMINAL_ICON,
        running: "Running pnpm test checkout",
        done: "Ran pnpm test checkout",
        stopped: "Stopped pnpm test checkout",
        description: Some("9 passed"),
        ms: 2200,
        detail: Detail::Code {
            code: "✓ checkout/route.test.ts (9 tests)
Tests  9 passed",
            language: "bash",
            added: &[],
            removed: &[],
            errors: &[],
        },
    },
];

#[derive(Clone, Copy, PartialEq)]
enum Run {
    Running,
    Stopped,
    Done,
}

#[component]
pub fn CTrace2() -> impl IntoView {
    let run = RwSignal::new(Run::Running);
    // Étapes finies ; celle qui porte ce numéro est en cours.
    let finished = RwSignal::new(0_usize);
    let chars = RwSignal::new(0_usize);
    // Seules les lignes que le lecteur a lui-même ouvertes ou fermées y sont.
    let opened = RwSignal::new(HashMap::<usize, bool>::new());
    Effect::new(move |_| {
        let live = finished.get();
        let Some(step) = STEPS.get(live).filter(|_| run.get() == Run::Running) else { return };
        let timer = match step.detail {
            Detail::Text(text) if chars.get() < text.len() => {
                set_timeout_with_handle(move || chars.update(|chars| *chars += 3), Duration::from_millis(24))
            }
            _ => set_timeout_with_handle(
                move || {
                    finished.set(live + 1);
                    if live + 1 == STEPS.len() {
                        run.set(Run::Done);
                    }
                },
                Duration::from_millis(step.ms),
            ),
        };
        if let Ok(timer) = timer {
            on_cleanup(move || timer.clear());
        }
    });
    let on_toggle_run = move |_| {
        if run.get_untracked() == Run::Running {
            return run.set(Run::Stopped);
        }
        finished.set(0);
        chars.set(0);
        opened.set(HashMap::new());
        run.set(Run::Running);
    };
    let row = move |index: usize| {
        let step = &STEPS[index];
        let is_live = Memo::new(move |_| run.get() == Run::Running && index == finished.get());
        let was_stopped = Memo::new(move |_| run.get() == Run::Stopped && index == finished.get());
        let line = move || {
            let title = move || match (is_live.get(), was_stopped.get()) {
                (true, _) => step.running,
                (_, true) => step.stopped,
                _ => step.done,
            };
            let description = move || {
                step.description
                    .filter(|_| !is_live.get() && !was_stopped.get())
                    .map(|text| view! { <TraceDescription>{text}</TraceDescription> })
            };
            let icon = Signal::derive(move || if was_stopped.get() { lucide::CIRCLE_STOP_ICON } else { step.icon });
            view! {
                <TraceLine status=MaybeProp::derive(move || is_live.get().then_some(TraceLineStatus::Running))>
                    <TraceIcon>
                        <Icon icon=icon />
                    </TraceIcon>
                    <TraceTitle>{title}</TraceTitle>
                    {description}
                </TraceLine>
            }
        };
        let content = move || match step.detail {
            Detail::Text(text) => {
                let length = move || if is_live.get() { chars.get().min(text.len()) } else { text.len() };
                let shown = move || Some(&text[..length()]).filter(|shown| !shown.is_empty());
                view! { <p class="text-pretty">{shown}</p> }.into_any()
            }
            Detail::Code { code, language, added, removed, errors } => view! {
                <CodeBlock
                    code=code
                    language=language
                    diff=CodeBlockDiffSpec { added: added.into(), removed: removed.into() }
                    line_levels=CodeBlockLevelSpec { error: errors.into(), ..Default::default() }
                    label=format!("Output of {}", step.done)
                />
            }
            .into_any(),
        };
        // Une étape qui n'a rien produit reste une simple ligne.
        let has_detail = Memo::new(move |_| {
            !was_stopped.get() && (index < finished.get() || (is_live.get() && matches!(step.detail, Detail::Text(_))))
        });
        let open = Signal::derive(move || opened.read().get(&index).copied().unwrap_or_else(|| is_live.get()));
        move || {
            if !has_detail.get() {
                return line().into_any();
            }
            view! {
                <TraceCollapsible
                    open=open
                    on_open_change=move |open| {
                        opened.update(|opened| {
                            opened.insert(index, open);
                        });
                    }
                >
                    <TraceCollapsibleTrigger>{line()}</TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>{content()}</TraceCollapsibleContent>
                </TraceCollapsible>
            }
            .into_any()
        }
    };
    let status = move || match run.get() {
        Run::Done => format!("Finished in {} steps", STEPS.len()),
        Run::Stopped => "Stopped by you".to_string(),
        Run::Running => "Working".to_string(),
    };
    view! {
        <div class="flex w-full max-w-md flex-col gap-4 text-sm">
            <Trace>
                <For each=move || 0..STEPS.len().min(finished.get() + 1) key=|index| *index children=row />
            </Trace>
            <div class="flex items-center gap-3">
                <Button size=ButtonSize::Sm variant=ButtonVariant::Outline on:click=on_toggle_run>
                    {move || if run.get() == Run::Running { "Stop" } else { "Run again" }}
                </Button>
                <p role="status" class="text-muted-foreground text-xs">
                    {status}
                </p>
            </div>
        </div>
    }
}
