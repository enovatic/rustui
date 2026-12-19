use leptos::html;
use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

struct Advisory {
    id: &'static str,
    package: &'static str,
    version: &'static str,
    is_high: bool,
    kind: &'static str,
    issue: &'static str,
    /// D'apps/web au paquet vulnérable, avant puis après la correction.
    path: &'static [&'static str],
    fixed_path: &'static [&'static str],
    action: &'static str,
    done: &'static str,
    why: &'static str,
}

static ADVISORIES: [Advisory; 3] = [
    Advisory {
        id: "CVE-2024-45296",
        package: "path-to-regexp",
        version: "0.1.7",
        is_high: true,
        kind: "ReDoS",
        issue: "Backtracking regex in route parsing, fixed in 0.1.10",
        path: &["express 4.19.2", "path-to-regexp 0.1.7"],
        fixed_path: &["express 4.20.0", "path-to-regexp 0.1.10"],
        action: "Upgrade express to 4.20.0",
        done: "Upgraded express to 4.20.0",
        why: "express 4.19.2 pins 0.1.7, so express itself has to move.",
    },
    Advisory {
        id: "CVE-2024-4068",
        package: "braces",
        version: "3.0.2",
        is_high: true,
        kind: "Memory exhaustion",
        issue: "No limit on input length, fixed in 3.0.3",
        path: &["lint-staged 15.2.2", "micromatch 4.0.5", "braces 3.0.2"],
        fixed_path: &["lint-staged 15.2.2", "micromatch 4.0.5", "braces 3.0.3"],
        action: "Update the lockfile",
        done: "Updated braces to 3.0.3",
        why: "micromatch asks for ^3.0.2, which already allows 3.0.3.",
    },
    Advisory {
        id: "CVE-2024-55565",
        package: "nanoid",
        version: "3.3.7",
        is_high: false,
        kind: "Predictable IDs",
        issue: "Non-integer sizes weaken the output, fixed in 3.3.8",
        path: &["postcss 8.4.38", "nanoid 3.3.7"],
        fixed_path: &["postcss 8.4.38", "nanoid 3.3.8"],
        action: "Update the lockfile",
        done: "Updated nanoid to 3.3.8",
        why: "postcss asks for ^3.3.7, which already allows 3.3.8.",
    },
];

#[component]
fn AdvisoryRow(advisory: &'static Advisory, fixed: RwSignal<Vec<&'static str>>) -> impl IntoView {
    let trigger_ref = NodeRef::<html::Button>::new();
    let is_fixed = Memo::new(move |_| fixed.with(|fixed| fixed.contains(&advisory.id)));
    // Le bouton est dans le panneau qu'il change : le focus revient à la ligne.
    let on_fix = move |_| {
        fixed.update(|fixed| fixed.push(advisory.id));
        if let Some(trigger) = trigger_ref.get_untracked() {
            let _ = trigger.focus();
        }
    };
    let icon =
        Signal::derive(move || if is_fixed.get() { lucide::SHIELD_CHECK_ICON } else { lucide::SHIELD_ALERT_ICON });
    let title = move || match is_fixed.get() {
        true => advisory.done.to_string(),
        false => format!("{} in {} {}", advisory.kind, advisory.package, advisory.version),
    };
    let severity = move || {
        let (variant, label) = if advisory.is_high {
            (BadgeVariant::DestructiveLight, "high")
        } else {
            (BadgeVariant::WarningLight, "moderate")
        };
        view! { <Badge variant=variant>{label}</Badge> }
    };
    let step = |step: &'static str| {
        view! {
            <TraceLine>
                <TraceIcon>
                    <Icon icon=lucide::CORNER_DOWN_RIGHT_ICON />
                </TraceIcon>
                <TraceTitle>
                    <code class="text-xs">{step}</code>
                </TraceTitle>
            </TraceLine>
        }
    };
    let path = move || {
        let path = if is_fixed.get() { advisory.fixed_path } else { advisory.path };
        path.iter().copied().map(step).collect_view()
    };
    let remedy = move || match is_fixed.get() {
        true => view! { <p>{advisory.why}</p> }.into_any(),
        false => view! {
            <div class="flex items-center gap-3">
                <Button size=ButtonSize::Xs variant=ButtonVariant::Outline on:click=on_fix>
                    {advisory.action}
                </Button>
                <code class="text-xs">{advisory.id}</code>
            </div>
        }
        .into_any(),
    };
    view! {
        <TraceCollapsible>
            <TraceCollapsibleTrigger {..} node_ref=trigger_ref>
                <TraceLine>
                    <TraceIcon>
                        <Icon icon=icon />
                    </TraceIcon>
                    <TraceTitle>{title}</TraceTitle>
                    {move || (!is_fixed.get()).then(severity)}
                </TraceLine>
            </TraceCollapsibleTrigger>
            <TraceCollapsibleContent>
                <div class="flex flex-col gap-3">
                    <p>{advisory.issue} "."</p>
                    <Trace>
                        <TraceLine>
                            <TraceTitle>"apps/web"</TraceTitle>
                        </TraceLine>
                        {path}
                    </Trace>
                    {remedy}
                </div>
            </TraceCollapsibleContent>
        </TraceCollapsible>
    }
}

#[component]
pub fn CTrace16() -> impl IntoView {
    let fixed = RwSignal::new(Vec::<&'static str>::new());
    let summary = move || {
        fixed.with(|fixed| {
            let open = || ADVISORIES.iter().filter(|advisory| !fixed.contains(&advisory.id));
            match open().count() {
                0 => "all fixed".to_string(),
                count => format!("{count} open, {} high", open().filter(|advisory| advisory.is_high).count()),
            }
        })
    };
    let announcement = move || {
        let last = fixed.with(|fixed| fixed.last().copied());
        ADVISORIES.iter().find(|advisory| Some(advisory.id) == last).map(|advisory| advisory.done)
    };
    view! {
        <div class="flex w-full max-w-md flex-col gap-4 text-sm">
            <Trace>
                <TraceLine>
                    <TraceIcon>
                        <Icon icon=lucide::PACKAGE_ICON />
                    </TraceIcon>
                    <TraceTitle>"Audited 1,284 dependencies"</TraceTitle>
                    <TraceDescription>{summary}</TraceDescription>
                </TraceLine>
                {ADVISORIES.iter().map(|advisory| view! { <AdvisoryRow advisory=advisory fixed=fixed /> }).collect_view()}
            </Trace>
            <p role="status" class="sr-only">
                {announcement}
            </p>
        </div>
    }
}
