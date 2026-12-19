use leptos::prelude::*;
use leptos::web_sys::{FormData, SubmitEvent};
use rustui::*;

/// Value and label.
type Choice = (&'static str, &'static str);

const SOURCES: [Choice; 4] = [
    ("colleague", "A colleague mentioned it"),
    ("talk", "A conference talk"),
    ("search", "Search"),
    ("newsletter", "A newsletter"),
];

const REPLACING: [Choice; 3] = [
    ("spreadsheet", "A spreadsheet and a group chat"),
    ("legacy", "A tool we have outgrown"),
    ("nothing", "Nothing, this is new for us"),
];

const TIMELINES: [Choice; 3] =
    [("month", "Inside a month"), ("quarter", "This quarter"), ("exploring", "Still exploring")];

const OTHER: &str = "c-questionnaire-3-other";

/// No choices here: they only hand out the single-key shortcuts, which would compete with the text field.
fn items() -> Vec<QuestionnaireEntry> {
    ["source", "replacing", "timeline"].map(|name| QuestionnaireEntry::new(name).required()).to_vec()
}

#[derive(Clone)]
struct Answers {
    source: String,
    replacing: String,
    timeline: String,
}

/// A value matching no choice is the typed answer, so it comes back as written. The radios and the input share one field
/// name, held by whichever carries the answer: a question never submits two values.
fn answer_of(options: &[Choice], data: &FormData, name: &str) -> String {
    let value = data.get(name).as_string().filter(|value| !value.trim().is_empty());
    let Some(value) = value else { return "Not answered".to_string() };
    options.iter().find(|(own, _)| *own == value).map_or(value, |(_, label)| label.to_string())
}

#[component]
fn Row(label: &'static str, value: String) -> impl IntoView {
    view! {
        <div class="grid min-w-0 gap-0.5">
            <dt class="text-muted-foreground text-sm">{label}</dt>
            <dd class="text-sm font-medium">{value}</dd>
        </div>
    }
}

/// Header and answers of a question inside the card. CardHeader sits between the fieldset and its title, so the title id
/// has to name the group again.
#[component]
fn Question(name: &'static str, title: &'static str, description: &'static str, children: Children) -> impl IntoView {
    let id = format!("c-questionnaire-3-{name}");
    let title_id = id.clone();
    view! {
        <QuestionnaireItem name=name required=true attr:aria-labelledby=id>
            <CardHeader>
                <QuestionnaireTitle id=title_id render=card_title_as()>
                    {title}
                </QuestionnaireTitle>
                <QuestionnaireDescription render=card_description_as()>{description}</QuestionnaireDescription>
                <CardAction>
                    <QuestionnaireProgress />
                </CardAction>
            </CardHeader>
            <CardContent>
                <QuestionnaireChoices>{children()}</QuestionnaireChoices>
                <QuestionnaireError />
            </CardContent>
        </QuestionnaireItem>
    }
}

fn choices(options: &[Choice]) -> impl IntoView + use<> {
    let choice = |&(value, label): &Choice| view! { <QuestionnaireChoice value=value>{label}</QuestionnaireChoice> };
    options.iter().map(choice).collect_view()
}

#[component]
pub fn CQuestionnaire3() -> impl IntoView {
    let answers = RwSignal::new(None::<Answers>);
    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Ok(data) = FormData::new_with_form(&event_target(&ev)) else { return };
        answers.set(Some(Answers {
            source: answer_of(&SOURCES, &data, "source"),
            replacing: answer_of(&REPLACING, &data, "replacing"),
            timeline: answer_of(&TIMELINES, &data, "timeline"),
        }));
    };
    move || match answers.get() {
        Some(answers_given) => view! {
            <Card class="mx-auto w-full max-w-md">
                <CardHeader>
                    <CardTitle>"Thanks, that helps"</CardTitle>
                    <CardDescription>
                        "Your answers are attached to the account, so nobody has to ask again on the onboarding call."
                    </CardDescription>
                </CardHeader>
                <CardContent>
                    <dl class="grid gap-3">
                        <Row label="Heard about us" value=answers_given.source />
                        <Row label="Replacing" value=answers_given.replacing />
                        <Row label="Live by" value=answers_given.timeline />
                    </dl>
                </CardContent>
                <CardFooter>
                    <Button size=ButtonSize::Sm variant=ButtonVariant::Outline on:click=move |_| answers.set(None)>
                        "Answer again"
                    </Button>
                </CardFooter>
            </Card>
        }
        .into_any(),
        None => view! {
            <Questionnaire class="mx-auto w-full max-w-md" default_item="source" items=items() on_submit=on_submit>
                <Card>
                    <Question
                        name="source"
                        title="How did you first hear about us?"
                        description="Pick the closest match, or write in what actually happened."
                    >
                        {choices(&SOURCES)}
                        // A visible label rather than a placeholder, which is no accessible name and goes with the first key.
                        <div class="grid gap-1.5">
                            <Label html_for=OTHER>"Somewhere else"</Label>
                            <QuestionnaireInput id=OTHER placeholder="Tell us where" />
                        </div>
                    </Question>
                    <Question
                        name="replacing"
                        title="What are you replacing?"
                        description="It changes which import we offer you first."
                    >
                        {choices(&REPLACING)}
                    </Question>
                    <Question
                        name="timeline"
                        title="When do you want to be live?"
                        description="An honest answer is more useful than an ambitious one."
                    >
                        {choices(&TIMELINES)}
                    </Question>
                    <CardFooter>
                        <QuestionnaireActions class="w-full">
                            <QuestionnairePrevious />
                            <QuestionnaireNext>"Next"</QuestionnaireNext>
                            <QuestionnaireSubmit>"Send answers"</QuestionnaireSubmit>
                        </QuestionnaireActions>
                    </CardFooter>
                </Card>
            </Questionnaire>
        }
        .into_any(),
    }
}
