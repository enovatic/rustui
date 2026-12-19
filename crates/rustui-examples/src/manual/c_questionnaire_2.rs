use leptos::prelude::*;
use leptos::web_sys::{FormData, SubmitEvent};
use rustui::*;

/// Value and label.
type Choice = (&'static str, &'static str);

/// Value, label and hint.
const WORKFLOWS: [(&str, &str, &str); 6] = [
    ("digest", "Daily digest", "One summary of yesterday, sent at 08:00"),
    ("releases", "Release notes", "Posted to the channel whenever a version ships"),
    ("incidents", "Incident alerts", "Raised the moment a service starts degrading"),
    ("rollup", "Weekly roll-up", "Team activity, every Friday afternoon"),
    ("billing", "Billing reminders", "Three working days before an invoice falls due"),
    ("access", "Access reviews", "A quarterly check on who can see what"),
];

const REVIEWERS: [Choice; 3] =
    [("author", "Whoever wrote the change"), ("lead", "A named team lead"), ("rota", "The reviewer on rota that week")];

const CADENCES: [Choice; 3] =
    [("daily", "Every weekday morning"), ("weekly", "Once a week"), ("monthly", "Once a month")];

/// The letter shortcuts are handed out from this list. `required` on a question with several answers means at least one.
fn items() -> Vec<QuestionnaireEntry> {
    vec![
        QuestionnaireEntry::new("workflows").required().choices(WORKFLOWS.map(|(value, ..)| value)),
        QuestionnaireEntry::new("reviewer").required().choices(REVIEWERS.map(|(value, _)| value)),
        QuestionnaireEntry::new("cadence").required().choices(CADENCES.map(|(value, _)| value)),
    ]
}

#[derive(Clone)]
struct Summary {
    workflows: Vec<&'static str>,
    reviewer: String,
    cadence: String,
}

fn label_of(options: &[Choice], data: &FormData, name: &str) -> String {
    let value = data.get(name).as_string();
    let found = options.iter().find(|(own, _)| Some(*own) == value.as_deref());
    found.map_or("Not answered", |(_, label)| label).to_string()
}

/// A question with several answers writes one entry per checked value: `get_all` reads them as a list.
fn summary_of(data: &FormData) -> Summary {
    let values: Vec<String> = data.get_all("workflows").iter().filter_map(|value| value.as_string()).collect();
    let chosen = |(value, label, _): (&str, &'static str, &str)| values.iter().any(|own| own == value).then_some(label);
    Summary {
        workflows: WORKFLOWS.into_iter().filter_map(chosen).collect(),
        reviewer: label_of(&REVIEWERS, data, "reviewer"),
        cadence: label_of(&CADENCES, data, "cadence"),
    }
}

fn choices(options: [Choice; 3]) -> impl IntoView {
    options
        .map(|(value, label)| view! { <QuestionnaireChoice value=value>{label}</QuestionnaireChoice> })
        .collect_view()
}

#[component]
pub fn CQuestionnaire2() -> impl IntoView {
    let selected = RwSignal::new(Vec::<&'static str>::new());
    let summary = RwSignal::new(None::<Summary>);
    let toggle = move |value: &'static str, on: bool| {
        selected.update(|all| {
            all.retain(|own| *own != value);
            if on {
                all.push(value);
            }
        });
    };
    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        summary.set(FormData::new_with_form(&event_target(&ev)).ok().map(|data| summary_of(&data)));
    };
    // The flow is rebuilt after the summary: the running count has to start again with it.
    let start_over = move |_| {
        summary.set(None);
        selected.set(Vec::new());
    };
    move || match summary.get() {
        Some(Summary { workflows, reviewer, cadence }) => {
            let count = workflows.len();
            view! {
                <Card class="mx-auto w-full max-w-md">
                    <CardHeader>
                        <CardTitle>"Notifications switched on"</CardTitle>
                        <CardDescription>
                            {count}" of "{WORKFLOWS.len()}" workflows will start sending from tomorrow."
                        </CardDescription>
                    </CardHeader>
                    <CardContent>
                        <div class="grid gap-3">
                            <div class="flex flex-wrap gap-1.5">
                                {workflows
                                    .into_iter()
                                    .map(|label| view! { <Badge variant=BadgeVariant::Secondary>{label}</Badge> })
                                    .collect_view()}
                            </div>
                            <p class="text-muted-foreground text-sm">
                                "Reviewed by "{reviewer.to_lowercase()}", delivered"" "{cadence.to_lowercase()}"."
                            </p>
                        </div>
                    </CardContent>
                    <CardFooter>
                        <Button size=ButtonSize::Sm variant=ButtonVariant::Outline on:click=start_over>
                            "Change answers"
                        </Button>
                    </CardFooter>
                </Card>
            }
            .into_any()
        }
        None => view! {
            <Questionnaire
                class="mx-auto w-full max-w-md"
                default_item="workflows"
                items=items()
                shortcuts=QuestionnaireShortcuts::Letters
                on_submit=on_submit
            >
                <div class="flex items-center justify-between gap-2">
                    <QuestionnaireProgress />
                    <Badge variant=BadgeVariant::PrimaryLight>
                        {move || selected.read().len()}" of "{WORKFLOWS.len()}" selected"
                    </Badge>
                </div>
                <QuestionnaireItem name="workflows" multiple=true required=true>
                    <QuestionnaireTitle>"Which workflows should we switch on?"</QuestionnaireTitle>
                    <QuestionnaireChoices>
                        {WORKFLOWS
                            .map(|(value, label, hint)| {
                                view! {
                                    <QuestionnaireChoice value=value on_checked_change=move |on| toggle(value, on)>
                                        {label}
                                        <QuestionnaireChoiceDescription>{hint}</QuestionnaireChoiceDescription>
                                    </QuestionnaireChoice>
                                }
                            })
                            .collect_view()}
                    </QuestionnaireChoices>
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireItem name="reviewer" required=true>
                    <QuestionnaireTitle>"Who reviews changes before they ship?"</QuestionnaireTitle>
                    <QuestionnaireChoices>{choices(REVIEWERS)}</QuestionnaireChoices>
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireItem name="cadence" required=true>
                    <QuestionnaireTitle>"How often should the digest arrive?"</QuestionnaireTitle>
                    <QuestionnaireChoices>{choices(CADENCES)}</QuestionnaireChoices>
                    <QuestionnaireError />
                </QuestionnaireItem>
                <QuestionnaireActions>
                    <QuestionnairePrevious />
                    <QuestionnaireNext>"Next"</QuestionnaireNext>
                    <QuestionnaireSubmit>"Turn these on"</QuestionnaireSubmit>
                </QuestionnaireActions>
            </Questionnaire>
        }
        .into_any(),
    }
}
