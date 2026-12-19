use leptos::prelude::*;
use leptos::web_sys::{FormData, SubmitEvent};
use rustui::*;

/// Value and label.
type Choice = (&'static str, &'static str);

const REGIONS: [Choice; 3] =
    [("us", "United States"), ("eu", "European Union"), ("self-managed", "A region you manage")];

const PLANS: [Choice; 3] = [("starter", "Starter"), ("growth", "Growth"), ("enterprise", "Enterprise")];

const SIGNERS: [Choice; 3] =
    [("me", "I sign it myself"), ("legal", "Our legal team"), ("admin", "A named administrator")];

const PLAN_CONFLICT: &str = "A region you manage is available on Enterprise. Pick another plan, or change the region.";

fn items() -> Vec<QuestionnaireEntry> {
    ["region", "plan", "signer"].map(|name| QuestionnaireEntry::new(name).required()).to_vec()
}

#[derive(Clone)]
struct Summary {
    region: String,
    plan: String,
    signer: String,
}

fn label_of(options: &[Choice], data: &FormData, name: &str) -> String {
    let value = data.get(name).as_string();
    let found = options.iter().find(|(own, _)| Some(*own) == value.as_deref());
    found.map_or("Not answered", |(_, label)| label).to_string()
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
    title: &'static str,
    description: &'static str,
    #[prop(optional)] error: Option<RwSignal<Option<&'static str>>>,
    children: Children,
) -> impl IntoView {
    let id = format!("c-questionnaire-6-{name}");
    let title_id = id.clone();
    // Without a message of our own, the usual one comes back for an unanswered question.
    let message = Signal::derive(move || error.and_then(|error| error.get()).map(String::from));
    let invalid = Signal::derive(move || message.get().is_some());
    view! {
        <QuestionnaireItem name=name required=true invalid=invalid attr:aria-labelledby=id>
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
                <QuestionnaireError message=message />
            </CardContent>
        </QuestionnaireItem>
    }
}

#[component]
pub fn CQuestionnaire6() -> impl IntoView {
    // Holding the position here is what makes the walk back possible: writing to it moves the visitor.
    let item = RwSignal::new("region".to_string());
    let plan_error = RwSignal::new(None::<&'static str>);
    let summary = RwSignal::new(None::<Summary>);
    // The rule spans two answers, so it runs on submit, once every question is known to have one.
    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Ok(data) = FormData::new_with_form(&event_target(&ev)) else { return };
        let is = |name: &str, value: &str| data.get(name).as_string().as_deref() == Some(value);
        if is("region", "self-managed") && is("plan", "starter") {
            plan_error.set(Some(PLAN_CONFLICT));
            item.set("plan".to_string());
            return;
        }
        summary.set(Some(Summary {
            region: label_of(&REGIONS, &data, "region"),
            plan: label_of(&PLANS, &data, "plan"),
            signer: label_of(&SIGNERS, &data, "signer"),
        }));
    };
    let start_over = move |_| {
        summary.set(None);
        plan_error.set(None);
        item.set("region".to_string());
    };
    // Either answer can resolve the conflict: both questions clear the message as they change.
    let choices = move |options: [Choice; 3]| {
        options
            .map(|(value, label)| {
                view! {
                    <QuestionnaireChoice value=value on_checked_change=move |_| plan_error.set(None)>
                        {label}
                    </QuestionnaireChoice>
                }
            })
            .collect_view()
    };
    move || {
        match summary.get() {
        Some(Summary { region, plan, signer }) => view! {
            <Card class="mx-auto w-full max-w-md">
                <CardHeader>
                    <CardTitle>"Agreement on its way"</CardTitle>
                    <CardDescription>
                        "The data agreement has been drafted against these three answers and sent for signature."
                    </CardDescription>
                </CardHeader>
                <CardContent>
                    <dl class="grid gap-3">
                        <Row label="Data residency" value=region />
                        <Row label="Plan" value=plan />
                        <Row label="Signed by" value=signer />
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
            <Questionnaire
                class="mx-auto w-full max-w-md"
                item=item
                items=items()
                on_item_change=move |name| item.set(name)
                on_submit=on_submit
            >
                <Card>
                    <Question
                        name="region"
                        title="Where should your data live?"
                        description="Residency is fixed once the workspace is created."
                    >
                        {choices(REGIONS)}
                    </Question>
                    <Question
                        name="plan"
                        title="Which plan are you on?"
                        description="Not every region is offered on every plan."
                        error=plan_error
                    >
                        {choices(PLANS)}
                    </Question>
                    <Question
                        name="signer"
                        title="Who signs the data agreement?"
                        description="We send it for signature as soon as this flow is finished."
                    >
                        {SIGNERS
                            .map(|(value, label)| view! { <QuestionnaireChoice value=value>{label}</QuestionnaireChoice> })
                            .collect_view()}
                    </Question>
                    <CardFooter>
                        <QuestionnaireActions class="w-full">
                            <QuestionnairePrevious />
                            <QuestionnaireNext>"Next"</QuestionnaireNext>
                            <QuestionnaireSubmit>"Request the agreement"</QuestionnaireSubmit>
                        </QuestionnaireActions>
                    </CardFooter>
                </Card>
            </Questionnaire>
        }
        .into_any(),
    }
    }
}
