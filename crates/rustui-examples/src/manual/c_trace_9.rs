use leptos::html;
use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq)]
enum JobState {
    Done,
    Failed,
    Running,
    Pending,
}

impl JobState {
    const fn status(self) -> Option<TraceLineStatus> {
        match self {
            Self::Done => None,
            Self::Failed => Some(TraceLineStatus::Error),
            Self::Running => Some(TraceLineStatus::Running),
            Self::Pending => Some(TraceLineStatus::Pending),
        }
    }
}

/// Titre, durée, et sortie de l'étape si elle a échoué.
type Step = (&'static str, &'static str, Option<&'static str>);

#[derive(Clone, Copy)]
struct Job {
    done: &'static str,
    failed: &'static str,
    running: &'static str,
    pending: &'static str,
    duration: &'static str,
    initial: JobState,
    steps: fn(JobState) -> &'static [Step],
}

impl Job {
    const fn title(self, state: JobState) -> &'static str {
        match state {
            JobState::Done => self.done,
            JobState::Failed => self.failed,
            JobState::Running => self.running,
            JobState::Pending => self.pending,
        }
    }
}

const FAILURE_LOG: &str = "FAIL search-input.test.tsx
  × debounces keystrokes
    onSearch ran 3 times, expected 1
  × cancels the timer on unmount
    onSearch ran after unmount";

const JOBS: [Job; 4] = [
    Job {
        done: "Installed dependencies",
        failed: "Failed to install dependencies",
        running: "Installing dependencies",
        pending: "Install dependencies",
        duration: "38s",
        initial: JobState::Done,
        steps: |state| match state {
            JobState::Done => &[
                ("Restored the pnpm store from cache", "4s", None),
                ("Ran pnpm install --frozen-lockfile", "31s", None),
            ],
            _ => &[],
        },
    },
    Job {
        done: "Ran 418 tests",
        failed: "Tests failed, 2 of 418",
        running: "Running 418 tests",
        pending: "Run tests",
        duration: "1m 12s",
        initial: JobState::Failed,
        steps: |state| match state {
            JobState::Done => &[("Ran unit tests", "48s", None), ("Ran component tests", "24s", None)],
            JobState::Failed => {
                &[("Ran unit tests", "48s", None), ("Component tests failed", "24s", Some(FAILURE_LOG))]
            }
            _ => &[],
        },
    },
    Job {
        done: "Built the app",
        failed: "Build failed",
        running: "Building the app",
        pending: "Build the app",
        duration: "1m 3s",
        initial: JobState::Pending,
        steps: |_| &[],
    },
    Job {
        done: "Deployed a preview",
        failed: "Preview deploy failed",
        running: "Deploying a preview",
        pending: "Deploy a preview",
        duration: "18s",
        initial: JobState::Pending,
        steps: |_| &[],
    },
];

/// Tâches que relance le bouton : toutes, sauf la première, déjà réussie.
const RERUN: usize = JOBS.len() - 1;

fn step_row((title, duration, log): Step) -> AnyView {
    let line = view! {
        <TraceLine status=Signal::stored(log.map(|_| TraceLineStatus::Error))>
            <TraceTitle>{title}</TraceTitle>
            <TraceDescription>{duration}</TraceDescription>
        </TraceLine>
    };
    let Some(log) = log else { return line.into_any() };
    view! {
        <TraceCollapsible default_open=true>
            <TraceCollapsibleTrigger>{line}</TraceCollapsibleTrigger>
            <TraceCollapsibleContent>
                <CodeBlock
                    code=log
                    language="bash"
                    line_levels=CodeBlockLevelSpec { error: [2, 4].into(), ..Default::default() }
                    label="Failing test output"
                />
            </TraceCollapsibleContent>
        </TraceCollapsible>
    }
    .into_any()
}

#[component]
pub fn CTrace9() -> impl IntoView {
    // Tâches relancées et finies ; rien tant que le lecteur n'a pas relancé.
    let rerun = RwSignal::new(None::<usize>);
    let status_ref = NodeRef::<html::P>::new();
    let state_of = move |index: usize| match (rerun.get(), index.checked_sub(1)) {
        (Some(finished), Some(at)) if at < finished => JobState::Done,
        (Some(finished), Some(at)) if at == finished => JobState::Running,
        (Some(_), Some(_)) => JobState::Pending,
        _ => JOBS[index].initial,
    };
    Effect::new(move |_| {
        if let Some(finished) = rerun.get().filter(|finished| *finished < RERUN)
            && let Ok(timer) =
                set_timeout_with_handle(move || rerun.set(Some(finished + 1)), Duration::from_millis(1800))
        {
            on_cleanup(move || timer.clear());
        }
    });
    let row = move |(index, job): (usize, Job)| {
        let state = Memo::new(move |_| state_of(index));
        move || {
            let state = state.get();
            let icon = match state {
                JobState::Failed => view! { <Icon icon=lucide::CIRCLE_XICON /> }.into_any(),
                JobState::Pending => view! { <Icon icon=lucide::CIRCLE_DASHED_ICON /> }.into_any(),
                JobState::Running => {
                    view! { <Icon icon=lucide::LOADER_CIRCLE_ICON class="motion-safe:animate-spin" /> }.into_any()
                }
                JobState::Done => view! { <Icon icon=lucide::CIRCLE_CHECK_ICON /> }.into_any(),
            };
            let is_over = matches!(state, JobState::Done | JobState::Failed);
            let line = view! {
                <TraceLine status=Signal::stored(state.status())>
                    <TraceIcon>{icon}</TraceIcon>
                    <TraceTitle>{job.title(state)}</TraceTitle>
                    {is_over.then(|| view! { <TraceDescription>{job.duration}</TraceDescription> })}
                </TraceLine>
            };
            let steps = (job.steps)(state);
            if steps.is_empty() {
                return line.into_any();
            }
            view! {
                <TraceCollapsible default_open=state == JobState::Failed>
                    <TraceCollapsibleTrigger>{line}</TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>
                        <Trace>{steps.iter().copied().map(step_row).collect_view()}</Trace>
                    </TraceCollapsibleContent>
                </TraceCollapsible>
            }
            .into_any()
        }
    };
    let status = move || match rerun.get() {
        None => "Build and deploy wait on the tests".to_string(),
        Some(finished) if finished < RERUN => format!("Re-running {RERUN} jobs"),
        Some(_) => "All jobs passed".to_string(),
    };
    view! {
        <div class="flex w-full max-w-md flex-col gap-4 text-sm">
            <Trace>{JOBS.into_iter().enumerate().map(row).collect_view()}</Trace>
            <div class="flex items-center gap-3">
                // Le bouton se désactive lui-même : le focus passe à la ligne d'état.
                <Button
                    size=ButtonSize::Sm
                    variant=ButtonVariant::Outline
                    disabled=Signal::derive(move || rerun.get().is_some())
                    on:click=move |_| {
                        if let Some(status) = status_ref.get_untracked() {
                            let _ = status.focus();
                        }
                        rerun.set(Some(0));
                    }
                >
                    "Re-run failed jobs"
                </Button>
                <p
                    node_ref=status_ref
                    role="status"
                    tabindex="-1"
                    class="text-muted-foreground text-xs outline-none"
                >
                    {status}
                </p>
            </div>
        </div>
    }
}
