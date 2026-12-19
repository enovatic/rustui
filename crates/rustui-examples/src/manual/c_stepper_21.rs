use leptos::prelude::*;
use rustui::icons::{IconData, lucide};
use rustui::*;

#[derive(Clone, Copy)]
enum Severity {
    High,
    Mild,
}

struct Step {
    name: &'static str,
    findings: u32,
    severity: Option<Severity>,
    checks: &'static [&'static str],
}

const fn step(name: &'static str, findings: u32, severity: Option<Severity>, checks: &'static [&'static str]) -> Step {
    Step { name, findings, severity, checks }
}

const HIGH: Option<Severity> = Some(Severity::High);
const MILD: Option<Severity> = Some(Severity::Mild);

/// Areas hold numbered steps and steps hold checks. The checks are what the stepper moves through.
const AREAS: [(&str, IconData, &[Step]); 4] = [
    (
        "Endpoint Security",
        lucide::MONITOR_SMARTPHONE_ICON,
        &[
            step("Inventory", 248, None, &["Device Discovery", "Agent Coverage", "Installed Software"]),
            step(
                "Threat Detection",
                12,
                None,
                &["Overview", "Suspicious Activity", "Malware Events", "Network Anomalies"],
            ),
            step("Vulnerabilities", 37, HIGH, &["Critical CVEs", "Missing Patches", "Exposed Services"]),
            step("Policies", 8, None, &["Disk Encryption", "Firewall Rules", "Screen Lock"]),
            step("Quarantine", 5, None, &["Isolated Devices", "Held Files"]),
            step("Response", 7, MILD, &["Open Incidents", "Remediation"]),
        ],
    ),
    (
        "Identity & Access",
        lucide::KEY_ROUND_ICON,
        &[
            step("Accounts", 64, None, &["Privileged Users", "Stale Accounts"]),
            step("Authentication", 9, HIGH, &["MFA Coverage", "Password Policy"]),
        ],
    ),
    (
        "Application Security",
        lucide::BRACES_ICON,
        &[
            step("Dependencies", 112, HIGH, &["Known CVEs", "License Risks"]),
            step("Code Scanning", 23, None, &["Hardcoded Secrets", "Injection Flaws"]),
        ],
    ),
    (
        "Data Protection",
        lucide::DATABASE_ZAP_ICON,
        &[
            step("Encryption", 4, None, &["Data at Rest", "Data in Transit"]),
            step("Backups", 3, MILD, &["Retention", "Restore Tests"]),
        ],
    ),
];

#[derive(Clone, Copy, PartialEq)]
enum Status {
    Complete,
    Current,
    Upcoming,
}

#[derive(Clone, Default)]
struct Node {
    /// Index path: `0.1.1` is Endpoint Security, Threat Detection, Suspicious Activity.
    id: String,
    name: &'static str,
    icon: Option<IconData>,
    findings: Option<u32>,
    severity: Option<Severity>,
    children: Vec<String>,
    /// Positions of the first and last check under this node.
    first: usize,
    last: usize,
}

impl Node {
    fn status(&self, progress: usize) -> Status {
        if self.last < progress {
            Status::Complete
        } else if self.first > progress {
            Status::Upcoming
        } else {
            Status::Current
        }
    }

    /// Announced in place of the row, so it carries the count, the severity and the status.
    fn spoken_name(&self, progress: usize) -> String {
        let mut name = self.name.to_string();
        if let Some(count) = self.findings {
            name += &format!(", {count} findings");
        }
        match self.severity {
            Some(Severity::High) => name += ", High severity",
            Some(Severity::Mild) => name += ", Mild severity",
            None => {}
        }
        name += match self.status(progress) {
            Status::Complete => ", complete",
            Status::Current => ", in progress",
            Status::Upcoming => ", pending",
        };
        name
    }
}

fn nodes() -> Vec<Node> {
    let child_ids = |id: &str, count: usize| (0..count).map(|index| format!("{id}.{index}")).collect::<Vec<_>>();
    let mut nodes = Vec::new();
    let mut next = 0;
    for (index, (name, icon, steps)) in AREAS.into_iter().enumerate() {
        let (id, start) = (index.to_string(), next);
        let children = child_ids(&id, steps.len());
        for (id, step) in children.iter().zip(steps) {
            let children = child_ids(id, step.checks.len());
            let first = next;
            for (id, name) in children.iter().zip(step.checks) {
                nodes.push(Node { id: id.clone(), name, first: next, last: next, ..Node::default() });
                next += 1;
            }
            nodes.push(Node {
                id: id.clone(),
                name: step.name,
                findings: Some(step.findings),
                severity: step.severity,
                children,
                first,
                last: next - 1,
                ..Node::default()
            });
        }
        nodes.push(Node { id, name, icon: Some(icon), children, first: start, last: next - 1, ..Node::default() });
    }
    let areas = (0..AREAS.len()).map(|index| index.to_string()).collect();
    nodes.push(Node { id: "root".to_string(), children: areas, last: next - 1, ..Node::default() });
    nodes
}

fn folders_above(id: &str) -> Vec<String> {
    id.match_indices('.').map(|(at, _)| id[..at].to_string()).collect()
}

/// Rows sit flush and each draws the guides it sits under, so a guide stops at the end of its branch.
const GUIDES: &str = "relative not-last:pb-0 before:absolute before:inset-y-0 before:-start-1 before:w-(--tree-padding) before:bg-[repeating-linear-gradient(to_right,transparent_0,transparent_calc(var(--tree-indent)-1px),var(--border)_calc(var(--tree-indent)-1px),var(--border)_calc(var(--tree-indent)))] rtl:before:-scale-x-100";

const TRACK: &str = r#"<circle cx="8" cy="8" r="7" stroke-dasharray="3 1" class="stroke-ring/50"></circle>"#;
/// Only the arc spins: the dashed track holds still.
const ARC: &str = r#"<circle cx="8" cy="8" r="7" stroke-dasharray="17 27" stroke-dashoffset="14.4" class="stroke-success origin-center motion-safe:animate-spin"></circle>"#;

fn status_icon(status: Status) -> AnyView {
    if status == Status::Complete {
        return view! {
            <span class="border-success bg-success/10 text-success flex size-4 items-center justify-center rounded-full border">
                <Icon icon=lucide::CHECK_ICON class="size-3" />
            </span>
        }
        .into_any();
    }
    let arc = if status == Status::Current { ARC } else { "" };
    view! {
        <svg
            viewBox="0 0 16 16"
            fill="none"
            stroke-width="1.6"
            aria-hidden="true"
            class="size-4"
            inner_html=format!("{TRACK}{arc}")
        ></svg>
    }
    .into_any()
}

#[component]
fn Row(item: TreeItemInstance<Node>, active: Signal<String>, progress: Signal<usize>) -> impl IntoView {
    let node = item.data();
    let Node { id, name, icon, findings, severity, .. } = node.clone();
    let status = Memo::new(move |_| node.status(progress.get()));
    let current = move || status.get() == Status::Current;
    let lead = match icon {
        Some(icon) => view! { <Icon icon=icon class="size-4" /> }.into_any(),
        None if item.is_folder() => {
            let variant = move || match status.get() {
                Status::Upcoming => BadgeVariant::WarningLight,
                _ => BadgeVariant::SuccessLight,
            };
            let number = item.index_in_parent() + 1;
            view! {
                <Badge variant=Signal::derive(variant) radius=BadgeRadius::Full>
                    {number}
                </Badge>
            }
            .into_any()
        }
        None => view! {
            <span class="flex size-4.5 shrink-0 items-center justify-center">
                {move || status_icon(status.get())}
            </span>
        }
        .into_any(),
    };
    let label = Signal::derive(move || {
        cn!(
            "h-8 gap-1.5 bg-transparent font-medium not-in-data-[folder=true]:ps-2 [&>svg:first-child]:size-3.5",
            if current() { "[&>svg]:text-foreground" } else { "[&>svg]:text-ring" }
        )
    });
    let severity = severity.map(|severity| {
        let (variant, text) = match severity {
            Severity::High => (BadgeVariant::DestructiveLight, "High"),
            Severity::Mild => (BadgeVariant::SuccessLight, "Mild"),
        };
        view! {
            <Badge variant=variant class="ms-auto">
                {text}
            </Badge>
        }
    });
    let review = move || {
        (icon.is_some() && current()).then(|| {
            view! {
                <Badge
                    variant=BadgeVariant::FocusLight
                    class="ms-auto border-blue-500/15 bg-blue-500/10 text-blue-900 dark:border-blue-500/25 dark:bg-blue-500/15 dark:text-blue-400"
                >
                    "Review"
                </Badge>
            }
        })
    };
    view! {
        <TreeItem
            item=item
            class=GUIDES
            attr:aria-current=move || (active.get() == id).then_some("step")
        >
            <TreeItemLabel class=label>
                {lead}
                <span class=move || cn!("truncate", if current() { "" } else { "text-muted-foreground" })>{name}</span>
                {findings.map(|count| view! { <Badge variant=BadgeVariant::Outline>{count}</Badge> })}
                {severity}
                {review}
            </TreeItemLabel>
        </TreeItem>
    }
}

#[component]
pub fn CStepper21() -> impl IntoView {
    let all = nodes();
    // Ids of the checks, in order.
    let checks: Vec<String> = all.iter().filter(|node| node.children.is_empty()).map(|node| node.id.clone()).collect();
    let count = checks.len();
    let (all, checks) = (StoredValue::new(all), StoredValue::new(checks));
    let node = move |id: &str| all.with_value(|all| all.iter().find(|node| node.id == id).cloned()).unwrap_or_default();

    let position = RwSignal::new(node("0.1.1").first);
    // Next on the last check finishes the review: every row then reads complete.
    let all_done = RwSignal::new(false);
    let active = Signal::derive(move || checks.with_value(|checks| checks[position.get()].clone()));
    let progress = Signal::derive(move || if all_done.get() { count } else { position.get() });

    let tree = use_tree(TreeOptions {
        expanded_items: folders_above(&active.get_untracked()),
        focused_item: Some(active.get_untracked()),
        // Pinned to the active check, so a click on a folder does not move it.
        selectable: true,
        selection: Some(Signal::derive(move || if all_done.get() { Vec::new() } else { vec![active.get()] })),
        on_primary_action: Some(Callback::new(move |id: String| {
            let node = node(&id);
            if node.children.is_empty() {
                position.set(node.first);
                all_done.set(false);
            }
        })),
        ..TreeOptions::new(
            "root",
            node,
            move |node: &Node| node.spoken_name(progress.get()),
            |node| node.children.clone(),
        )
    });

    let prev = NodeRef::<leptos::html::Button>::new();
    let next = NodeRef::<leptos::html::Button>::new();
    let focus = move |button: NodeRef<leptos::html::Button>| {
        if let Some(button) = button.get_untracked() {
            let _ = button.focus();
        }
    };
    // Folds the branch being left, opens the one of the new check, and moves the tab stop of the tree along.
    let go_to = move |index: usize| {
        let left = folders_above(&active.get_untracked());
        position.set(index);
        let check = active.get_untracked();
        let path = folders_above(&check);
        left.iter().filter(|id| !path.contains(id)).for_each(|id| tree.item(id).collapse());
        path.iter().for_each(|id| tree.item(id).expand());
        tree.item(check).set_focused();
        // The pressed button disables itself at either end, so focus moves to its partner.
        if index == 0 {
            focus(next);
        }
    };
    let back = move |_| {
        if all_done.get_untracked() { all_done.set(false) } else { go_to(position.get_untracked() - 1) }
    };
    let forward = move |_| {
        if position.get_untracked() == count - 1 {
            all_done.set(true);
            focus(prev);
        } else {
            go_to(position.get_untracked() + 1);
        }
    };

    let summary = move || {
        if all_done.get() {
            return view! {
                <p class="text-muted-foreground text-xs">"All " {count} " checks done"</p>
                <p class="text-sm font-medium">"Review complete"</p>
                <p class="text-muted-foreground text-sm">"Security review" " finished across every area"</p>
            }
            .into_any();
        }
        let id = active.get();
        let path = folders_above(&id);
        let (area, step) = (node(&path[0]), node(&path[1]));
        view! {
            <p class="text-muted-foreground text-xs">
                "Check "
                {position.get() - step.first + 1}
                " of"
                " "
                {step.last - step.first + 1}
            </p>
            <p class="text-sm font-medium">{node(&id).name}</p>
            <p class="text-muted-foreground text-sm">{step.name} " in " {area.name}</p>
        }
        .into_any()
    };
    let label_id = "c-stepper-21-label";
    view! {
        <div class="@container w-full">
            <div class="mx-auto flex max-w-72 flex-col gap-6 @lg:max-w-none @lg:flex-row @lg:items-start">
                <span id=label_id class="sr-only">
                    "Security review"
                </span>
                <Tree tree=tree class="@lg:w-72 @lg:shrink-0" attr:aria-labelledby=label_id>
                    <For each=move || tree.items() key=|item| item.id() let:item>
                        <Row item=item active=active progress=progress />
                    </For>
                </Tree>
                // A line across while the columns stack, a line between them once side by side.
                <Separator class="@lg:hidden" attr:aria-hidden="true" />
                <Separator orientation=Orientation::Vertical class="hidden @lg:block" attr:aria-hidden="true" />
                <div class="min-w-0 flex-1 px-2 @lg:px-0">
                    <div role="status" class="flex flex-col gap-1">
                        {summary}
                    </div>
                    <div class="mt-3 flex justify-start gap-2">
                        <Button
                            variant=ButtonVariant::Outline
                            size=ButtonSize::Sm
                            disabled=Signal::derive(move || position.get() == 0 && !all_done.get())
                            {..}
                            node_ref=prev
                            on:click=back
                        >
                            "Previous"
                        </Button>
                        <Button
                            variant=ButtonVariant::Outline
                            size=ButtonSize::Sm
                            disabled=Signal::derive(move || all_done.get())
                            {..}
                            node_ref=next
                            on:click=forward
                        >
                            "Next"
                        </Button>
                    </div>
                </div>
            </div>
        </div>
    }
}
