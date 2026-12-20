use leptos::prelude::*;
use leptos::web_sys::{FormData, SubmitEvent};
use rustui::icons::lucide;
use rustui::*;

/// Value and label.
type Choice = (&'static str, &'static str);

const USAGE: [Choice; 3] =
    [("solo", "Just me"), ("team", "A team inside one company"), ("agency", "Client work across several companies")];

struct Person {
    value: &'static str,
    name: &'static str,
    role: &'static str,
    initials: &'static str,
    photo: &'static str,
}

const OWNERS: [Person; 4] = [
    Person {
        value: "amara",
        name: "Amara Boateng",
        role: "Operations lead",
        initials: "AB",
        photo: "https://images.unsplash.com/photo-1494790108377-be9c29b29330?w=96&h=96&dpr=2&q=80",
    },
    Person {
        value: "ines",
        name: "Ines Roca",
        role: "Delivery manager",
        initials: "IR",
        photo: "https://images.unsplash.com/photo-1438761681033-6461ffad8d80?w=96&h=96&dpr=2&q=80",
    },
    Person {
        value: "theo",
        name: "Theo Lindqvist",
        role: "Engineering manager",
        initials: "TL",
        photo: "https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80",
    },
    Person {
        value: "daniel",
        name: "Daniel Okafor",
        role: "Finance partner",
        initials: "DO",
        photo: "https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80",
    },
];

const IMPORTS: [Choice; 3] = [
    ("projects", "Projects and their tasks"),
    ("people", "People and their roles"),
    ("files", "Files and attachments"),
];

const STARTS: [Choice; 3] =
    [("now", "Right away"), ("week", "Later this week"), ("later", "After the team is briefed")];

#[derive(Clone)]
struct Summary {
    usage: String,
    /// A question out of the flow keeps its fields out of the form.
    owner: Option<&'static str>,
    first: String,
    start: String,
}

fn label_of(options: &[Choice], data: &FormData, name: &str) -> String {
    let value = data.get(name).as_string();
    let found = options.iter().find(|(own, _)| Some(*own) == value.as_deref());
    found.map_or("Not answered", |(_, label)| label).to_string()
}

/// Header and answers of a question inside the card. CardHeader sits between the fieldset and its title, so the title id
/// has to name the group again.
#[component]
fn Question(
    name: &'static str,
    title: &'static str,
    description: &'static str,
    #[prop(into, optional)] disabled: MaybeProp<bool>,
    children: Children,
) -> impl IntoView {
    let id = format!("c-questionnaire-7-{name}");
    let title_id = id.clone();
    view! {
        <QuestionnaireItem name=name required=true disabled=disabled attr:aria-labelledby=id>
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

fn choices(options: [Choice; 3]) -> impl IntoView {
    options
        .map(|(value, label)| view! { <QuestionnaireChoice value=value>{label}</QuestionnaireChoice> })
        .collect_view()
}

#[component]
fn Row(label: &'static str, value: String, #[prop(optional)] class: &'static str) -> impl IntoView {
    view! {
        <div class="grid min-w-0 gap-0.5">
            <dt class="text-muted-foreground text-sm">{label}</dt>
            <dd class=cn!("text-sm font-medium", class)>{value}</dd>
        </div>
    }
}

#[component]
pub fn CQuestionnaire7() -> impl IntoView {
    let usage = RwSignal::new(String::new());
    let summary = RwSignal::new(None::<Summary>);
    // Nothing is picked at first, so the branch starts shut and the counter at three. It reads "1 of 4" once it opens.
    let alone = Memo::new(move |_| !matches!(usage.read().as_str(), "team" | "agency"));
    let items = Signal::derive(move || {
        vec![
            QuestionnaireEntry::new("usage").required(),
            QuestionnaireEntry::new("owner").required().disabled(alone.get()),
            QuestionnaireEntry::new("import").required(),
            QuestionnaireEntry::new("start").required(),
        ]
    });
    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        let Ok(data) = FormData::new_with_form(&event_target(&ev)) else { return };
        let owner = data.get("owner").as_string();
        summary.set(Some(Summary {
            usage: label_of(&USAGE, &data, "usage"),
            owner: OWNERS.iter().find(|person| Some(person.value) == owner.as_deref()).map(|person| person.name),
            first: label_of(&IMPORTS, &data, "import"),
            start: label_of(&STARTS, &data, "start"),
        }));
    };
    move || match summary.get() {
        Some(result) => view! {
            <Card class="mx-auto w-full max-w-md">
                <CardHeader>
                    <CardTitle>"Workspace created"</CardTitle>
                    <CardDescription>
                        "The import runs in the background. You can start using the workspace before it finishes."
                    </CardDescription>
                </CardHeader>
                <CardContent>
                    <dl class="grid gap-3">
                        <Row label="Used for" value=result.usage />
                        <Row
                            label="Owner"
                            value=result.owner.unwrap_or("Not applicable").to_string()
                            class=if result.owner.is_none() { "text-muted-foreground" } else { "" }
                        />
                        <Row label="Importing" value=result.first />
                        <Row label="Starting" value=result.start />
                    </dl>
                </CardContent>
                <CardFooter>
                    <Button size=ButtonSize::Sm variant=ButtonVariant::Outline on:click=move |_| summary.set(None)>
                        "Create another"
                    </Button>
                </CardFooter>
            </Card>
        }
        .into_any(),
        None => view! {
            // A form reset restores the answers but knows nothing about our own state: the branch closes here too.
            <Questionnaire
                class="mx-auto w-full max-w-md"
                items=items
                on_reset=move |_| usage.set(String::new())
                on_submit=on_submit
            >
                <Card>
                    <Question
                        name="usage"
                        title="How will your team use this?"
                        description="Shared workspaces add a question about who owns them."
                    >
                        // Controlling one question means controlling all of its choices.
                        {USAGE
                            .map(|(value, label)| {
                                view! {
                                    <QuestionnaireChoice
                                        value=value
                                        checked=Signal::derive(move || usage.read().as_str() == value)
                                        on_checked_change=move |_| usage.set(value.to_string())
                                    >
                                        {label}
                                    </QuestionnaireChoice>
                                }
                            })
                            .collect_view()}
                    </Question>
                    <Question
                        name="owner"
                        title="Who should own the workspace?"
                        description="The owner manages billing and can invite everyone else."
                        disabled=alone
                    >
                        {OWNERS
                            .iter()
                            .map(|person| {
                                view! {
                                    <QuestionnaireChoice value=person.value>
                                        <span class="flex min-w-0 items-center gap-2.5">
                                            <Avatar size=AvatarSize::Sm>
                                                <AvatarImage src=person.photo alt="" />
                                                <AvatarFallback>{person.initials}</AvatarFallback>
                                            </Avatar>
                                            <span class="truncate">{person.name}</span>
                                        </span>
                                        <QuestionnaireChoiceDescription>{person.role}</QuestionnaireChoiceDescription>
                                    </QuestionnaireChoice>
                                }
                            })
                            .collect_view()}
                    </Question>
                    <Question
                        name="import"
                        title="What should we import first?"
                        description="The rest follows once the first import has been checked."
                    >
                        {choices(IMPORTS)}
                    </Question>
                    <Question
                        name="start"
                        title="When do you want to start?"
                        description="Nothing reaches your team until you say so."
                    >
                        {choices(STARTS)}
                    </Question>
                    <CardFooter>
                        <QuestionnaireActions class="w-full">
                            <QuestionnairePrevious />
                            <QuestionnaireNext>"Next"</QuestionnaireNext>
                            <QuestionnaireSubmit>"Create the workspace"</QuestionnaireSubmit>
                        </QuestionnaireActions>
                    </CardFooter>
                </Card>
                // Outside the row of actions, whose three columns are already taken.
                <div class="flex justify-end">
                    <Button r#type="reset" size=ButtonSize::Sm variant=ButtonVariant::Outline>
                        <Icon icon=lucide::ROTATE_CCW_ICON attr:data-icon="inline-start" />
                        "Start over"
                    </Button>
                </div>
            </Questionnaire>
        }
        .into_any(),
    }
}
