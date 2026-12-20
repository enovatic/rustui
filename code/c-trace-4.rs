use leptos::html;
use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq)]
enum AgentState {
    Running,
    Done,
    Failed,
}

#[derive(Clone, Copy)]
struct Call {
    title: &'static str,
    description: Option<&'static str>,
    status: Option<TraceLineStatus>,
    output: Option<&'static str>,
}

const fn call(title: &'static str) -> Call {
    Call { title, description: None, status: None, output: None }
}

const fn finished(title: &'static str, description: &'static str) -> Call {
    Call { description: Some(description), ..call(title) }
}

const fn running(title: &'static str) -> Call {
    Call { status: Some(TraceLineStatus::Running), ..call(title) }
}

#[derive(Clone, Copy)]
struct Agent {
    title: fn(AgentState) -> &'static str,
    calls: fn(AgentState) -> &'static [Call],
    result: Option<&'static str>,
}

const EXPLORER_CALLS: &[Call] = &[finished("Searched for seatPrice", "9 results"), call("Read lib/billing/plans.ts")];

const AGENTS: [Agent; 3] = [
    Agent {
        title: |state| match state {
            AgentState::Running => "Explorer is mapping the billing code",
            AgentState::Done => "Explorer mapped the billing code",
            AgentState::Failed => "Explorer failed",
        },
        calls: |state| if state == AgentState::Failed { &[] } else { EXPLORER_CALLS },
        result: Some("Found 3 fixed seat prices: plans.ts, the webhook and the invoice preview."),
    },
    Agent {
        title: |state| match state {
            AgentState::Running => "Implementer is editing 2 files",
            AgentState::Done => "Implementer edited 2 files",
            AgentState::Failed => "Implementer failed",
        },
        calls: |state| match state {
            AgentState::Running => {
                const { &[finished("Edited lib/billing/plans.ts", "+38 -12"), running("Creating lib/billing/meter.ts")] }
            }
            AgentState::Done => {
                const {
                    &[
                        finished("Edited lib/billing/plans.ts", "+38 -12"),
                        finished("Created lib/billing/meter.ts", "+64"),
                    ]
                }
            }
            AgentState::Failed => &[],
        },
        result: None,
    },
    Agent {
        title: |state| match state {
            AgentState::Running => "Test writer is running the billing suite",
            AgentState::Done => "Test writer added 6 passing tests",
            AgentState::Failed => "Test writer's suite did not compile",
        },
        calls: |state| match state {
            AgentState::Running => {
                const { &[finished("Wrote tests/billing/meter.test.ts", "+92"), running("Running pnpm test billing")] }
            }
            AgentState::Done => {
                const {
                    &[
                        finished("Wrote tests/billing/meter.test.ts", "+92"),
                        finished("Ran pnpm test billing", "6 passed"),
                    ]
                }
            }
            AgentState::Failed => {
                const {
                    &[
                        finished("Wrote tests/billing/meter.test.ts", "+92"),
                        Call {
                            status: Some(TraceLineStatus::Error),
                            output: Some(
                                "FAIL tests/billing/meter.test.ts
Error: Cannot find module '@/lib/billing/meter'",
                            ),
                            ..call("Failed to run pnpm test billing")
                        },
                    ]
                }
            }
        },
        result: None,
    },
];

const IMPLEMENTER: usize = 1;
const TESTS: usize = 2;

fn call_line(call: Call) -> impl IntoView {
    view! {
        <TraceLine status=Signal::stored(call.status)>
            <TraceIcon>
                <Icon icon=lucide::TERMINAL_ICON />
            </TraceIcon>
            <TraceTitle>{call.title}</TraceTitle>
            {call.description.map(|text| view! { <TraceDescription>{text}</TraceDescription> })}
        </TraceLine>
    }
}

fn call_row(call: Call) -> AnyView {
    let Some(output) = call.output else { return call_line(call).into_any() };
    view! {
        <TraceCollapsible default_open=true>
            <TraceCollapsibleTrigger>{call_line(call)}</TraceCollapsibleTrigger>
            <TraceCollapsibleContent>
                <CodeBlock
                    code=output
                    language="bash"
                    line_levels=CodeBlockLevelSpec { error: [2].into(), ..Default::default() }
                    label=call.title
                    wrap=true
                />
            </TraceCollapsibleContent>
        </TraceCollapsible>
    }
    .into_any()
}

#[component]
pub fn CTrace4() -> impl IntoView {
    let states = RwSignal::new([AgentState::Done, AgentState::Running, AgentState::Failed]);
    let status_ref = NodeRef::<html::P>::new();
    let count = move |wanted| states.read().iter().filter(|state| **state == wanted).count();
    Effect::new(move |_| {
        let busy = states.get().map(|state| state == AgentState::Running);
        if !busy.contains(&true) {
            return;
        }
        let finish = move || {
            states.update(|states| {
                for (state, _) in states.iter_mut().zip(busy).filter(|(_, busy)| *busy) {
                    *state = AgentState::Done;
                }
            });
        };
        if let Ok(timer) = set_timeout_with_handle(finish, Duration::from_millis(3200)) {
            on_cleanup(move || timer.clear());
        }
    });
    // L'état de l'ensemble se déduit de celui de chacun : ils ne peuvent pas se contredire.
    let overall = MaybeProp::derive(move || match (count(AgentState::Running), count(AgentState::Failed)) {
        (0, 0) => None,
        (0, _) => Some(TraceLineStatus::Error),
        _ => Some(TraceLineStatus::Running),
    });
    let summary = move || {
        let (running, failed) = (count(AgentState::Running), count(AgentState::Failed));
        let mut summary = format!("{} {} subagents", if running > 0 { "Running" } else { "Ran" }, AGENTS.len());
        if running > 0 {
            summary += &format!(", {running} still working");
        }
        if failed > 0 {
            summary += &format!(", {failed} failed");
        }
        summary
    };
    let agent_row = move |(index, agent): (usize, Agent)| {
        let state = Memo::new(move |_| states.read()[index]);
        let status = MaybeProp::derive(move || match state.get() {
            AgentState::Running => Some(TraceLineStatus::Running),
            AgentState::Failed => Some(TraceLineStatus::Error),
            AgentState::Done => None,
        });
        let calls = move || (agent.calls)(state.get());
        let result = move || {
            let text = agent.result.filter(|_| state.get() == AgentState::Done)?;
            Some(view! { <p class="text-pretty">{text}</p> })
        };
        view! {
            <TraceCollapsible>
                <TraceCollapsibleTrigger>
                    <TraceLine status=status>
                        <TraceIcon>
                            <Icon icon=lucide::BOT_ICON />
                        </TraceIcon>
                        <TraceTitle>{move || (agent.title)(state.get())}</TraceTitle>
                        <TraceDescription>{move || calls().len()} " calls"</TraceDescription>
                    </TraceLine>
                </TraceCollapsibleTrigger>
                <TraceCollapsibleContent keep_mounted=true>
                    <div class="flex flex-col gap-2">
                        <Trace>
                            <For each=move || calls().to_vec() key=|call| call.title children=call_row />
                        </Trace>
                        {result}
                    </div>
                </TraceCollapsibleContent>
            </TraceCollapsible>
        }
    };
    let status = move || match states.get() {
        [_, AgentState::Running, _] => "Retry opens once Implementer finishes",
        [_, _, AgentState::Failed] => "lib/billing/meter.ts exists now",
        [_, _, AgentState::Running] => "Retrying test writer",
        _ => "All subagents finished",
    };
    let can_retry = move || {
        let states = states.read();
        states[TESTS] == AgentState::Failed && states[IMPLEMENTER] == AgentState::Done
    };
    view! {
        <div class="flex w-full max-w-md flex-col gap-3 text-sm">
            <Trace>
                <TraceCollapsible default_open=true>
                    <TraceCollapsibleTrigger>
                        <TraceLine status=overall>
                            <TraceIcon>
                                <Icon icon=lucide::WORKFLOW_ICON />
                            </TraceIcon>
                            <TraceTitle>{summary}</TraceTitle>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent keep_mounted=true>
                        <Trace>{AGENTS.into_iter().enumerate().map(agent_row).collect_view()}</Trace>
                    </TraceCollapsibleContent>
                </TraceCollapsible>
            </Trace>
            <div class="flex items-center gap-3">
                // Le bouton se désactive lui-même : le focus passe à la ligne d'état.
                <Button
                    size=ButtonSize::Sm
                    variant=ButtonVariant::Outline
                    disabled=Signal::derive(move || !can_retry())
                    on:click=move |_| {
                        if let Some(status) = status_ref.get_untracked() {
                            let _ = status.focus();
                        }
                        states.update(|states| states[TESTS] = AgentState::Running);
                    }
                >
                    "Retry test writer"
                </Button>
                <p
                    node_ref=status_ref
                    role="status"
                    tabindex="-1"
                    class="text-muted-foreground min-w-0 text-xs outline-none"
                >
                    {status}
                </p>
            </div>
        </div>
    }
}
