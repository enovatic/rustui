use leptos::prelude::*;
use leptos::web_sys::{FormData, SubmitEvent};
use rustui::*;

struct Question {
    name: &'static str,
    title: &'static str,
    description: &'static str,
    /// Value, label and hint.
    choices: [(&'static str, &'static str, &'static str); 3],
}

/// Only the active question has a layout box: three questions of similar shape keep the card from jumping on each Next.
const QUESTIONS: [Question; 3] = [
    Question {
        name: "usage",
        title: "What will you use the workspace for?",
        description: "This picks the default views. Nothing here is permanent.",
        choices: [
            ("product", "Shipping product work", "Roadmap, sprint board and release notes"),
            ("clients", "Running client projects", "Separate spaces, budgets and approvals"),
            ("research", "Tracking research", "Interview notes, findings and shared tags"),
        ],
    },
    Question {
        name: "size",
        title: "How many people will join you?",
        description: "Seats stay flexible. This only sets a starting layout.",
        choices: [
            ("solo", "Just me", "One private space"),
            ("small", "2 to 10", "A shared space with light roles"),
            ("mid", "11 to 50", "Teams, groups and per-team defaults"),
        ],
    },
    Question {
        name: "first",
        title: "What should we set up first?",
        description: "The rest can be added from the sidebar at any point.",
        choices: [
            ("board", "A project board", "Intake, in progress and done"),
            ("report", "A weekly report", "Sent every Monday to whoever you pick"),
            ("import", "An import from your current tool", "Projects, people and comments come across"),
        ],
    },
];

/// The letter shortcuts are handed out from this list: without choices here, no shortcut badge shows.
fn items() -> Vec<QuestionnaireEntry> {
    let entry = |question: &Question| {
        QuestionnaireEntry::new(question.name).required().choices(question.choices.map(|(value, ..)| value))
    };
    QUESTIONS.iter().map(entry).collect()
}

/// The form carries the choice value, never the label: each answer is resolved back through `QUESTIONS`.
fn answers(data: &FormData) -> Vec<&'static str> {
    let label = |question: &Question| {
        let value = data.get(question.name).as_string();
        let choice = question.choices.iter().find(|(own, ..)| Some(*own) == value.as_deref());
        choice.map_or("Not answered", |(_, label, _)| *label)
    };
    QUESTIONS.iter().map(label).collect()
}

#[component]
pub fn CQuestionnaire1() -> impl IntoView {
    let summary = RwSignal::new(None::<Vec<&'static str>>);
    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        summary.set(FormData::new_with_form(&event_target(&ev)).ok().map(|data| answers(&data)));
    };
    // The finished state replaces the flow: a toast at the edge of the page would leave the visitor facing an unchanged form.
    move || {
        match summary.get() {
        Some(labels) => view! {
            <Card class="mx-auto w-full max-w-md">
                <CardHeader>
                    <CardTitle>"Your workspace is ready"</CardTitle>
                    <CardDescription>
                        "Built from the three answers below. Every one of them can be changed in settings later."
                    </CardDescription>
                </CardHeader>
                <CardContent>
                    <dl class="grid gap-3">
                        {QUESTIONS
                            .iter()
                            .zip(labels)
                            .map(|(question, label)| {
                                view! {
                                    <div class="grid min-w-0 gap-0.5">
                                        <dt class="text-muted-foreground text-sm">{question.title}</dt>
                                        <dd class="text-sm font-medium">{label}</dd>
                                    </div>
                                }
                            })
                            .collect_view()}
                    </dl>
                </CardContent>
                <CardFooter>
                    <Button size=ButtonSize::Sm variant=ButtonVariant::Outline on:click=move |_| summary.set(None)>
                        "Start over"
                    </Button>
                </CardFooter>
            </Card>
        }
        .into_any(),
        None => view! {
            // The root owns the keyboard: Cmd or Ctrl with Enter advances, the arrow keys walk answers and questions.
            <Questionnaire
                class="mx-auto w-full max-w-md"
                default_item="usage"
                items=items()
                shortcuts=QuestionnaireShortcuts::Letters
                on_submit=on_submit
            >
                <Card>
                    {QUESTIONS
                        .iter()
                        .map(|question| {
                            let title = format!("c-questionnaire-1-{}", question.name);
                            let title_id = title.clone();
                            view! {
                                // CardHeader sits between the fieldset and its title: `aria-labelledby` names the group again.
                                <QuestionnaireItem name=question.name required=true attr:aria-labelledby=title>
                                    <CardHeader>
                                        <QuestionnaireTitle id=title_id render=card_title_as()>
                                            {question.title}
                                        </QuestionnaireTitle>
                                        <QuestionnaireDescription render=card_description_as()>
                                            {question.description}
                                        </QuestionnaireDescription>
                                        <CardAction>
                                            <QuestionnaireProgress />
                                        </CardAction>
                                    </CardHeader>
                                    <CardContent>
                                        <QuestionnaireChoices>
                                            {question
                                                .choices
                                                .map(|(value, label, hint)| {
                                                    view! {
                                                        <QuestionnaireChoice value=value>
                                                            {label}
                                                            <QuestionnaireChoiceDescription>{hint}</QuestionnaireChoiceDescription>
                                                        </QuestionnaireChoice>
                                                    }
                                                })
                                                .collect_view()}
                                        </QuestionnaireChoices>
                                        <QuestionnaireError />
                                    </CardContent>
                                </QuestionnaireItem>
                            }
                        })
                        .collect_view()}
                    <CardFooter>
                        <QuestionnaireActions class="w-full">
                            <QuestionnairePrevious />
                            <QuestionnaireNext>"Next"</QuestionnaireNext>
                            <QuestionnaireSubmit>"Finish setup"</QuestionnaireSubmit>
                        </QuestionnaireActions>
                    </CardFooter>
                </Card>
            </Questionnaire>
        }
        .into_any(),
    }
    }
}
