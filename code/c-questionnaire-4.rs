use leptos::prelude::*;
use leptos::web_sys::{FormData, SubmitEvent};
use rustui::icons::lucide;
use rustui::*;

struct Question {
    name: &'static str,
    step: &'static str,
    title: &'static str,
    /// Value and label.
    choices: [(&'static str, &'static str); 3],
}

/// Four questions of three choices each, without descriptions, so every step is the same height.
const QUESTIONS: [Question; 4] = [
    Question {
        name: "source",
        step: "Source",
        title: "Where does the data come from?",
        choices: [
            ("warehouse", "A warehouse table"),
            ("stream", "An event stream"),
            ("uploads", "Files uploaded by hand"),
        ],
    },
    Question {
        name: "volume",
        step: "Volume",
        title: "How much arrives in a day?",
        choices: [("small", "Under 1M rows"), ("medium", "1M to 50M rows"), ("large", "More than 50M rows")],
    },
    Question {
        name: "alerting",
        step: "Alerting",
        title: "Who should be alerted when it stalls?",
        choices: [("oncall", "The on-call rota"), ("data", "The data team channel"), ("none", "Nobody yet")],
    },
    Question {
        name: "owner",
        step: "Owner",
        title: "Who owns the pipeline?",
        choices: [("me", "Me"), ("teammate", "A teammate"), ("undecided", "Still deciding")],
    },
];

fn items() -> Vec<QuestionnaireEntry> {
    QUESTIONS.iter().map(|question| QuestionnaireEntry::new(question.name).required()).collect()
}

/// One string for both readings: on screen, and announced by the progress bar.
fn step_label(state: QuestionnaireProgressState) -> String {
    let step = QUESTIONS.get(state.current.wrapping_sub(1)).map_or("", |question| question.step);
    format!("Step {} of {} - {step}", state.current, state.total)
}

/// The segments stay hidden from assistive technology, which already reads the position on the progress bar.
fn segments(state: Signal<QuestionnaireProgressState>) -> AnyView {
    let segment = move |index: usize| {
        let filled = move || if index < state.get().current { "bg-primary" } else { "bg-muted" };
        view! { <span class=move || cn!("h-1.5 flex-1 rounded-full", filled())></span> }
    };
    view! {
        <div aria-hidden="true" class="mb-2 flex gap-1.5">
            {move || (0..state.get().total).map(segment).collect_view()}
        </div>
        <span>{move || step_label(state.get())}</span>
    }
    .into_any()
}

#[component]
pub fn CQuestionnaire4() -> impl IntoView {
    let created = RwSignal::new(None::<String>);
    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Ok(data) = FormData::new_with_form(&event_target(&ev)) else { return };
        let value = data.get("source").as_string();
        let source = QUESTIONS[0].choices.iter().find(|(own, _)| Some(*own) == value.as_deref());
        created.set(Some(source.map_or("the chosen source".to_string(), |(_, label)| label.to_lowercase())));
    };
    move || match created.get() {
        // Empty, not a Card, for the ending: the flow itself runs without a frame.
        Some(source) => view! {
            <Empty class="mx-auto w-full max-w-md">
                <EmptyHeader>
                    <EmptyMedia variant=EmptyMediaVariant::Icon>
                        <Icon icon=lucide::CIRCLE_CHECK_ICON />
                    </EmptyMedia>
                    <EmptyTitle>"Pipeline queued"</EmptyTitle>
                    <EmptyDescription>
                        "We are provisioning a pipeline from "{source}
                        ". The first run starts as soon as the connection is verified."
                    </EmptyDescription>
                </EmptyHeader>
                <EmptyContent>
                    <Button size=ButtonSize::Sm variant=ButtonVariant::Outline on:click=move |_| created.set(None)>
                        "Set up another"
                    </Button>
                </EmptyContent>
            </Empty>
        }
        .into_any(),
        None => view! {
            <Questionnaire class="mx-auto w-full max-w-md" default_item="source" items=items() on_submit=on_submit>
                // `w-full` is needed: the bar is sized for "Question N of M" and would stop short of the questions.
                <QuestionnaireProgress class="w-full" label=step_label render=segments />
                {QUESTIONS
                    .iter()
                    .map(|question| {
                        view! {
                            <QuestionnaireItem name=question.name required=true>
                                <QuestionnaireTitle>{question.title}</QuestionnaireTitle>
                                <QuestionnaireChoices>
                                    {question
                                        .choices
                                        .map(|(value, label)| {
                                            view! { <QuestionnaireChoice value=value>{label}</QuestionnaireChoice> }
                                        })
                                        .collect_view()}
                                </QuestionnaireChoices>
                                <QuestionnaireError />
                            </QuestionnaireItem>
                        }
                    })
                    .collect_view()}
                <QuestionnaireActions>
                    <QuestionnairePrevious />
                    <QuestionnaireNext>"Next"</QuestionnaireNext>
                    <QuestionnaireSubmit>"Create the pipeline"</QuestionnaireSubmit>
                </QuestionnaireActions>
            </Questionnaire>
        }
        .into_any(),
    }
}
