use leptos::prelude::*;
use leptos::web_sys::{FormData, SubmitEvent};
use rustui::*;

/// Value and label.
type Choice = (&'static str, &'static str);

const CURRENT: [Choice; 3] =
    [("sheets", "Spreadsheets on a shared drive"), ("legacy", "An in-house tool"), ("vendor", "Another vendor")];

const WATCH: [Choice; 3] =
    [("fields", "Custom fields we cannot lose"), ("exports", "Historical exports"), ("sso", "Single sign-on")];

const WINDOWS: [Choice; 3] =
    [("weekend", "A weekend"), ("evening", "A weekday evening"), ("anytime", "Any time, we can take downtime")];

/// The second question is optional, which is the whole switch: Skip shows on that one only. Optional does not mean
/// passable: the visitor still has to answer or skip before Next moves on.
fn items() -> Vec<QuestionnaireEntry> {
    vec![
        QuestionnaireEntry::new("from").required(),
        QuestionnaireEntry::new("watch"),
        QuestionnaireEntry::new("window").required(),
    ]
}

const fn watch_badge(status: QuestionnaireStatus) -> (&'static str, BadgeVariant) {
    match status {
        QuestionnaireStatus::Answered => ("Optional - answered", BadgeVariant::PrimaryLight),
        QuestionnaireStatus::Skipped => ("Optional - skipped", BadgeVariant::Outline),
        QuestionnaireStatus::Unanswered => ("Optional - not answered", BadgeVariant::Secondary),
    }
}

#[derive(Clone)]
struct Summary {
    from: String,
    watch: String,
    window: String,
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
fn Question(
    name: &'static str,
    #[prop(default = true)] required: bool,
    #[prop(optional)] status: Option<RwSignal<QuestionnaireStatus>>,
    title: &'static str,
    description: &'static str,
    children: Children,
) -> impl IntoView {
    let id = format!("c-questionnaire-5-{name}");
    let title_id = id.clone();
    let on_status_change = move |next: QuestionnaireStatus| {
        if let Some(status) = status {
            status.set(next);
        }
    };
    view! {
        <QuestionnaireItem name=name required=required on_status_change=on_status_change attr:aria-labelledby=id>
            <CardHeader>
                <QuestionnaireTitle id=title_id render=card_title_as()>
                    {title}
                </QuestionnaireTitle>
                <QuestionnaireDescription render=card_description_as()>{description}</QuestionnaireDescription>
            </CardHeader>
            <CardContent>
                <QuestionnaireChoices>{children()}</QuestionnaireChoices>
                <QuestionnaireError />
            </CardContent>
        </QuestionnaireItem>
    }
}

fn choices(options: [Choice; 3]) -> impl IntoView {
    options
        .map(|(value, label)| view! { <QuestionnaireChoice value=value>{label}</QuestionnaireChoice> })
        .collect_view()
}

#[component]
pub fn CQuestionnaire5() -> impl IntoView {
    // Skipped and left blank both reach the form as nothing: only the status tells them apart.
    let watch = RwSignal::new(QuestionnaireStatus::Unanswered);
    let summary = RwSignal::new(None::<Summary>);
    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Ok(data) = FormData::new_with_form(&event_target(&ev)) else { return };
        let skipped = watch.get_untracked() == QuestionnaireStatus::Skipped;
        summary.set(Some(Summary {
            from: answer_of(&CURRENT, &data, "from"),
            watch: if skipped { "Skipped".to_string() } else { answer_of(&WATCH, &data, "watch") },
            window: answer_of(&WINDOWS, &data, "window"),
        }));
    };
    let start_over = move |_| {
        summary.set(None);
        watch.set(QuestionnaireStatus::Unanswered);
    };
    move || match summary.get() {
        Some(Summary { from, watch, window }) => view! {
            <Card class="mx-auto w-full max-w-md">
                <CardHeader>
                    <CardTitle>"Migration booked"</CardTitle>
                    <CardDescription>
                        "An engineer will confirm the window by email within one working day."
                    </CardDescription>
                </CardHeader>
                <CardContent>
                    <dl class="grid gap-3">
                        <Row label="Moving off" value=from />
                        <Row label="Watch out for" value=watch />
                        <Row label="Window" value=window />
                    </dl>
                </CardContent>
                <CardFooter>
                    <Button size=ButtonSize::Sm variant=ButtonVariant::Outline on:click=start_over>
                        "Start over"
                    </Button>
                </CardFooter>
            </Card>
        }
        .into_any(),
        None => view! {
            <Questionnaire class="mx-auto w-full max-w-md" default_item="from" items=items() on_submit=on_submit>
                // Outside the card on purpose: the progress and the badge stay put while the questions change.
                <div class="flex items-center justify-between gap-2">
                    <QuestionnaireProgress />
                    <Badge variant=Signal::derive(move || {
                        watch_badge(watch.get()).1
                    })>{move || watch_badge(watch.get()).0}</Badge>
                </div>
                <Card>
                    <Question
                        name="from"
                        title="What are you moving off?"
                        description="We have an importer for each of these."
                    >
                        {choices(CURRENT)}
                    </Question>
                    <Question
                        name="watch"
                        required=false
                        status=watch
                        title="Anything we should watch out for?"
                        description="Skip this if nothing comes to mind. It changes the plan, not the price."
                    >
                        {choices(WATCH)}
                        <QuestionnaireInput
                            placeholder="Something else"
                            attr:aria-label="Something else to watch out for"
                        />
                    </Question>
                    <Question
                        name="window"
                        title="When is your migration window?"
                        description="Expect roughly two hours of read-only access."
                    >
                        {choices(WINDOWS)}
                    </Question>
                    <CardFooter>
                        // Three columns, for Previous, Skip and Next or Submit: a fourth child would wrap.
                        <QuestionnaireActions class="w-full">
                            <QuestionnairePrevious />
                            <QuestionnaireSkip>"Skip for now"</QuestionnaireSkip>
                            <QuestionnaireNext>"Next"</QuestionnaireNext>
                            <QuestionnaireSubmit>"Book the migration"</QuestionnaireSubmit>
                        </QuestionnaireActions>
                    </CardFooter>
                </Card>
            </Questionnaire>
        }
        .into_any(),
    }
}
