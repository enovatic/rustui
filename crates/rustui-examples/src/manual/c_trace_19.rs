use leptos::prelude::*;
use rustui::icons::{IconData, lucide};
use rustui::*;

#[derive(Clone, Copy, PartialEq)]
enum Role {
    Viewer,
    Billing,
    Admin,
}

impl Role {
    const fn name(self) -> &'static str {
        match self {
            Self::Viewer => "Viewer",
            Self::Billing => "Billing admin",
            Self::Admin => "Admin",
        }
    }
}

struct Member {
    value: &'static str,
    label: &'static str,
    role: Role,
    has_mfa: bool,
}

struct Resource {
    value: &'static str,
    label: &'static str,
    roles: &'static [Role],
    needs_mfa: bool,
    shared_with: &'static [&'static str],
}

static MEMBERS: [Member; 3] = [
    Member { value: "maria", label: "Maria Lopez", role: Role::Viewer, has_mfa: true },
    Member { value: "sam", label: "Sam Okafor", role: Role::Billing, has_mfa: false },
    Member { value: "priya", label: "Priya Shah", role: Role::Admin, has_mfa: true },
];

static RESOURCES: [Resource; 3] = [
    Resource {
        value: "billing",
        label: "Billing settings",
        roles: &[Role::Billing, Role::Admin],
        needs_mfa: false,
        shared_with: &[],
    },
    Resource { value: "keys", label: "API keys", roles: &[Role::Admin], needs_mfa: true, shared_with: &[] },
    Resource {
        value: "deck",
        label: "Q3 board deck",
        roles: &[Role::Admin],
        needs_mfa: false,
        shared_with: &["maria"],
    },
];

#[derive(Clone, Copy, PartialEq)]
enum Verdict {
    Allow,
    Deny,
    Pass,
    Skipped,
}

impl Verdict {
    const fn icon(self) -> IconData {
        match self {
            Self::Allow => lucide::KEY_ROUND_ICON,
            Self::Deny => lucide::BAN_ICON,
            Self::Pass => lucide::CIRCLE_CHECK_ICON,
            Self::Skipped => lucide::CIRCLE_DASHED_ICON,
        }
    }

    /// L'icône est masquée aux lecteurs d'écran : la règle qui décide le dit aussi en mots.
    const fn prefix(self) -> &'static str {
        match self {
            Self::Allow => "Allowed: ",
            Self::Deny => "Denied: ",
            Self::Pass => "",
            Self::Skipped => "Not reached: ",
        }
    }

    const fn status(self) -> Option<TraceLineStatus> {
        match self {
            Self::Deny => Some(TraceLineStatus::Error),
            Self::Skipped => Some(TraceLineStatus::Pending),
            _ => None,
        }
    }
}

#[derive(Clone, PartialEq)]
struct Decision {
    rules: Vec<(String, Verdict)>,
    is_allowed: bool,
    text: String,
}

/// Les règles s'appliquent dans l'ordre et la première qui tranche décide ; les suivantes restent listées.
fn evaluate(member: &str, resource: &str) -> Decision {
    let member = MEMBERS.iter().find(|other| other.value == member).unwrap_or(&MEMBERS[0]);
    let resource = RESOURCES.iter().find(|other| other.value == resource).unwrap_or(&RESOURCES[0]);
    let first = member.label.split(' ').next().unwrap_or_default();
    let role = member.role.name();
    let mut rules = vec![(format!("{first} is a member of Northwind"), Verdict::Pass)];
    if resource.needs_mfa {
        rules.push(match member.has_mfa {
            true => (format!("Needs 2FA, and {first} has it on"), Verdict::Pass),
            false => (format!("Needs 2FA, and {first} has it off"), Verdict::Deny),
        });
    }
    rules.push(match resource.shared_with.contains(&member.value) {
        true => (format!("Shared with {first} directly"), Verdict::Allow),
        false => (format!("Not shared with {first} directly"), Verdict::Pass),
    });
    rules.push(match resource.roles.contains(&member.role) {
        true => (format!("The {role} role can open {}", resource.label), Verdict::Allow),
        false => {
            let wanted: Vec<_> = resource.roles.iter().map(|role| role.name()).collect();
            (format!("Needs {}, not {role}", wanted.join(" or ")), Verdict::Deny)
        }
    });
    let decided_at = rules.iter().position(|(_, verdict)| *verdict != Verdict::Pass).unwrap_or(rules.len() - 1);
    let is_allowed = rules[decided_at].1 == Verdict::Allow;
    for (_, verdict) in &mut rules[decided_at + 1..] {
        *verdict = Verdict::Skipped;
    }
    let outcome = if is_allowed { "can open" } else { "cannot open" };
    Decision { rules, is_allowed, text: format!("{first} {outcome} {}", resource.label) }
}

/// Texte d'une règle, précédé de son verdict quand elle en a un.
fn rule_text(text: &str, verdict: Verdict) -> String {
    match verdict.prefix() {
        "" => text.to_string(),
        prefix => format!("{prefix}{}{}", text[..1].to_lowercase(), &text[1..]),
    }
}

#[component]
fn Choice(
    id: &'static str,
    label: &'static str,
    items: Vec<(&'static str, &'static str)>,
    value: RwSignal<String>,
) -> impl IntoView {
    let options = items.clone();
    view! {
        <Field>
            <FieldLabel html_for=id>{label}</FieldLabel>
            <Select items=items value=value on_value_change=move |next| value.set(next)>
                <SelectTrigger id=id class="w-full">
                    <SelectValue />
                </SelectTrigger>
                <SelectContent>
                    {options
                        .iter()
                        .copied()
                        .map(|(value, label)| view! { <SelectItem value=value>{label}</SelectItem> })
                        .collect_view()}
                </SelectContent>
            </Select>
        </Field>
    }
}

#[component]
pub fn CTrace19() -> impl IntoView {
    let member = RwSignal::new("maria".to_string());
    let resource = RwSignal::new("billing".to_string());
    let decision = Memo::new(move |_| evaluate(&member.read(), &resource.read()));
    let is_allowed = move || decision.read().is_allowed;
    let rules = move || {
        let row = |(text, verdict): (String, Verdict)| {
            view! {
                <TraceLine status=Signal::stored(verdict.status())>
                    <TraceIcon>
                        <Icon icon=verdict.icon() />
                    </TraceIcon>
                    <TraceTitle>{rule_text(&text, verdict)}</TraceTitle>
                </TraceLine>
            }
        };
        decision.get().rules.into_iter().map(row).collect_view()
    };
    view! {
        <div class="flex w-full max-w-md flex-col gap-4 text-sm">
            <div class="grid grid-cols-2 gap-3">
                <Choice
                    id="access-member"
                    label="Member"
                    items=MEMBERS.iter().map(|member| (member.value, member.label)).collect()
                    value=member
                />
                <Choice
                    id="access-page"
                    label="Page"
                    items=RESOURCES.iter().map(|resource| (resource.value, resource.label)).collect()
                    value=resource
                />
            </div>
            <Trace>
                <TraceCollapsible default_open=true>
                    <TraceCollapsibleTrigger>
                        <TraceLine status=Signal::derive(move || (!is_allowed()).then_some(TraceLineStatus::Error))>
                            <TraceIcon>
                                <Icon icon=Signal::derive(move || {
                                    if is_allowed() { Verdict::Allow.icon() } else { Verdict::Deny.icon() }
                                }) />
                            </TraceIcon>
                            <TraceTitle>{move || decision.read().text.clone()}</TraceTitle>
                            <TraceDescription>{move || decision.read().rules.len()} " rules"</TraceDescription>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>
                        <Trace>{rules}</Trace>
                    </TraceCollapsibleContent>
                </TraceCollapsible>
            </Trace>
            // Seul le verdict est annoncé : relire chaque règle à chaque choix le noierait.
            <p role="status" class="sr-only">
                {move || decision.read().text.clone()}
            </p>
        </div>
    }
}
