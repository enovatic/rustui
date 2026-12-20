use leptos::ev::{KeyboardEvent, MouseEvent};
use leptos::prelude::*;
use rustui::icons::{IconData, lucide};
use rustui::*;

#[derive(Clone, Copy, PartialEq)]
enum Check {
    Passed,
    /// Number of issues to resolve.
    Failed(u32),
    Pending,
}

use Check::{Failed, Passed, Pending};

impl Check {
    /// Text color: the ring, the dot and the start of the connector below all paint with it.
    fn color(self) -> &'static str {
        match self {
            Passed => "text-success",
            Failed(_) => "text-destructive",
            Pending => "text-ring/80",
        }
    }

    fn end_color(self) -> &'static str {
        match self {
            Passed => "to-success",
            Failed(_) => "to-destructive",
            Pending => "to-ring/80",
        }
    }

    fn note(self) -> String {
        match self {
            Passed => "Passed with no issues.".to_string(),
            Failed(count) => format!("{} to resolve before payment.", issues(count)),
            Pending => "Waiting to run.".to_string(),
        }
    }
}

fn issues(count: u32) -> String {
    format!("{count} {}", if count == 1 { "issue" } else { "issues" })
}

const ORDERS: [(&str, [Check; 3]); 6] = [
    ("PO-2026-10021", [Failed(1), Failed(2), Pending]),
    ("PO-2026-10001", [Passed, Passed, Passed]),
    ("PO-2026-10024", [Passed, Pending, Pending]),
    ("PO-2026-10032", [Passed, Passed, Pending]),
    ("PO-2026-10011", [Pending, Pending, Pending]),
    ("PO-2026-10033", [Passed, Failed(3), Pending]),
];

/// The three-way invoice match: the checks an order passes or fails.
const MATCH: [&str; 3] = ["Document validation", "3-way line match", "Approve payment"];

/// What follows the approval. These are links, not steps: Previous and Next skip them.
const LINKS: [(&str, IconData); 2] =
    [("Schedule payment", lucide::CALENDAR_CLOCK_ICON), ("Post to ledger", lucide::BOOK_OPEN_ICON)];

#[derive(Clone, Copy)]
enum Kind {
    Folder(Option<(&'static str, BadgeVariant)>),
    /// A check, and the one that follows it.
    Step(Check, Option<Check>),
    Link(IconData),
}

#[derive(Clone)]
struct Item {
    name: &'static str,
    kind: Kind,
    children: Vec<String>,
}

/// Ids are paths: `PO-2026-10021/3WIM/Approve payment`.
fn item(id: &str) -> Item {
    let path: Vec<&str> = id.split('/').collect();
    let folder = |name, badge, children: &[&str]| Item {
        name,
        kind: Kind::Folder(badge),
        children: children.iter().map(|child| format!("{id}/{child}")).collect(),
    };
    let Some((order, checks)) = ORDERS.iter().find(|(order, _)| *order == path[0]) else {
        let children = ORDERS.iter().map(|(order, _)| order.to_string()).collect();
        return Item { name: "Purchase orders", kind: Kind::Folder(None), children };
    };
    match path[1..] {
        [] => {
            // A failed check sends the order to review, a fully passed match makes it ready to pay.
            let badge = if checks.iter().any(|check| matches!(check, Failed(_))) {
                Some(("Review", BadgeVariant::WarningLight))
            } else if *checks == [Passed; 3] {
                Some(("Ready", BadgeVariant::SuccessLight))
            } else {
                None
            };
            folder(order, badge, &["3WIM", "More"])
        }
        ["3WIM"] => folder("3WIM", None, &MATCH),
        ["More"] => folder("More", None, &LINKS.map(|(name, _)| name)),
        ["3WIM", step] => {
            let index = MATCH.iter().position(|name| *name == step).unwrap_or(0);
            let kind = Kind::Step(checks[index], checks.get(index + 1).copied());
            Item { name: MATCH[index], kind, children: Vec::new() }
        }
        _ => {
            let (name, icon) = LINKS.into_iter().find(|(name, _)| path.contains(name)).unwrap_or(LINKS[0]);
            Item { name, kind: Kind::Link(icon), children: Vec::new() }
        }
    }
}

/// Rows are named by `aria-label`, so it carries the badge and the status too.
fn spoken_name(item: &Item) -> String {
    let more = match item.kind {
        Kind::Folder(badge) => badge.map(|(badge, _)| badge.to_string()),
        Kind::Step(Passed, _) => Some("passed".to_string()),
        Kind::Step(Failed(count), _) => Some(format!("failed, {}", issues(count))),
        Kind::Step(Pending, _) => Some("pending".to_string()),
        Kind::Link(_) => None,
    };
    more.map_or(item.name.to_string(), |more| format!("{}, {more}", item.name))
}

/// Pulled back under the chevron of the group, so the rail continues that column. The connector overhangs
/// the next row and ignores the pointer: a click there reaches that row.
#[component]
fn Indicator(check: Check, next: Option<Check>) -> impl IntoView {
    let (icon, class) = match check {
        Passed => (lucide::CHECK_ICON, "size-3 text-white *:stroke-3"),
        Failed(_) => (lucide::XICON, "size-3 text-white *:stroke-3"),
        Pending => (lucide::CIRCLE_DASHED_ICON, "size-3 text-white"),
    };
    view! {
        <span
            aria-hidden="true"
            class=cn!(
                "relative -ms-4.25 flex size-5 shrink-0 items-center justify-center rounded-full border border-current",
                check.color()
            )
        >
            <span class="flex size-4 items-center justify-center rounded-full bg-current">
                <Icon icon=icon class=class />
            </span>
            {next.map(|next| {
                view! {
                    <span class=cn!(
                        "pointer-events-none absolute inset-x-0 top-5.25 mx-auto h-2.5 w-0.5 bg-linear-to-b from-current mask-[radial-gradient(circle_closest-side,#000_90%,transparent)] mask-size-[0.125rem_0.25rem] mask-center",
                        next.end_color()
                    ) />
                }
            })}
        </span>
    }
}

const LABEL: &str = "text-muted-foreground gap-1.5 bg-transparent px-1.5 font-medium whitespace-nowrap";

#[component]
fn Row(item: TreeItemInstance<Item>, menu_open: RwSignal<bool>) -> impl IntoView {
    let Item { name, kind, .. } = item.data();
    // Rows sit flush, so the guide under a chevron and the connectors run unbroken.
    let guide = if item.level() > 0 {
        "relative before:absolute before:inset-y-0 before:start-3.25 before:w-px before:-translate-x-1/2 before:bg-border rtl:before:translate-x-1/2"
    } else {
        ""
    };
    let row = cn!("not-last:pb-0", guide);
    let label = cn!(LABEL, "me-1.5 h-8 min-w-0 flex-1 not-in-data-[folder=true]:ps-1.5");
    match kind {
        Kind::Folder(badge) => {
            let badge = badge.map(|(badge, variant)| {
                view! {
                    <Badge variant=variant class="ms-auto">
                        {badge}
                    </Badge>
                }
            });
            view! {
                <TreeItem item=item class=row>
                    <TreeItemLabel class=cn!(
                        LABEL,
                        "in-aria-expanded:text-foreground [&>svg]:text-ring h-8 [&>svg]:size-3.5 in-aria-expanded:[&>svg]:text-current"
                    )>
                        {name}
                        {badge}
                    </TreeItemLabel>
                </TreeItem>
            }
            .into_any()
        }
        // The icon sits in the status column, so the label lines up with the checks above.
        Kind::Link(icon) => view! {
            <TreeItem item=item class=cn!(row, "flex items-center gap-1")>
                <span
                    aria-hidden="true"
                    class="text-ring -ms-4.25 flex size-5 shrink-0 items-center justify-center [&_svg]:size-3.5"
                >
                    <Icon icon=icon />
                </span>
                <TreeItemLabel class=label>
                    <span class="truncate">{name}</span>
                </TreeItemLabel>
            </TreeItem>
        }
        .into_any(),
        Kind::Step(check, next) => {
            let held = StoredValue::new(item.clone());
            let selected = Memo::new(move |_| held.with_value(|item| item.is_selected()));
            let actions = move || view! { <Actions item=held.get_value() name=name open=menu_open /> };
            let when_selected = move |value: &'static str| move || selected.get().then_some(value);
            let open_menu = move |ev: MouseEvent| {
                if selected.get_untracked() {
                    ev.prevent_default();
                    menu_open.set(true);
                }
            };
            let press = move |ev: KeyboardEvent| {
                if ev.target() != ev.current_target() {
                    return;
                }
                if selected.get_untracked() && ev.shift_key() && ev.key() == "F10" {
                    ev.prevent_default();
                    menu_open.set(true);
                } else if matches!(ev.key().as_str(), "Enter" | " ") {
                    ev.prevent_default();
                    held.with_value(|item| item.primary_action());
                }
            };
            let count = match check {
                Failed(count) => Some(count),
                _ => None,
            };
            // A div row, so it can hold the actions button. The tree keeps one Tab stop: that button is for
            // the pointer, and the row itself opens the menu on Shift+F10 or the context menu key.
            view! {
                <TreeItem
                    item=item
                    render=As::div()
                    class=cn!(row, "flex items-center gap-1")
                    attr:aria-current=when_selected("step")
                    attr:aria-haspopup=when_selected("menu")
                    attr:aria-keyshortcuts=when_selected("Shift+F10")
                    on:contextmenu=open_menu
                    on:keydown=press
                >
                    <Indicator check=check next=next />
                    <TreeItemLabel class=label>
                        <span class="truncate">{name}</span>
                        {count.map(|count| view! { <Badge variant=BadgeVariant::DestructiveLight>{count}</Badge> })}
                        {move || selected.get().then(actions)}
                    </TreeItemLabel>
                </TreeItem>
            }
            .into_any()
        }
    }
}

#[component]
fn Actions(item: TreeItemInstance<Item>, name: &'static str, open: RwSignal<bool>) -> impl IntoView {
    let button = button_as(ButtonVariant::Ghost, ButtonSize::IconXs)
        .attr("aria-label", format!("{name} actions"))
        .attr("tabindex", "-1")
        .attr("aria-hidden", "true")
        .with_class("text-ring ms-auto -me-1.25".to_string());
    view! {
        <DropdownMenu open=open on_open_change=move |next| open.set(next)>
            <DropdownMenuTrigger render=button>
                <Icon icon=lucide::ELLIPSIS_VERTICAL_ICON class="size-3.5" />
            </DropdownMenuTrigger>
            <DropdownMenuContent align=Align::End final_focus=move |()| item.element() class="w-40">
                <DropdownMenuItem>"Re-run step"</DropdownMenuItem>
                <DropdownMenuItem>"Assign reviewer"</DropdownMenuItem>
                <DropdownMenuItem>"Add comment"</DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

#[component]
pub fn CStepper20() -> impl IntoView {
    // Every check in tree order, across orders: the list Previous and Next walk.
    let steps: Vec<String> =
        ORDERS.iter().flat_map(|(order, _)| MATCH.iter().map(move |step| format!("{order}/3WIM/{step}"))).collect();
    let last = steps.len() - 1;
    let steps = StoredValue::new(steps);
    let position = RwSignal::new(0);
    let active = Signal::derive(move || steps.with_value(|steps| steps[position.get()].clone()));
    let menu_open = RwSignal::new(false);

    let tree = use_tree(TreeOptions {
        expanded_items: ["PO-2026-10021", "PO-2026-10021/3WIM"].map(String::from).to_vec(),
        focused_item: Some(active.get_untracked()),
        // Pinned to the active step: only an action on a step, Previous or Next moves it.
        selectable: true,
        selection: Some(Signal::derive(move || vec![active.get()])),
        on_primary_action: Some(Callback::new(move |id: String| {
            if let Some(index) = steps.with_value(|steps| steps.iter().position(|step| *step == id)) {
                position.set(index);
            }
        })),
        ..TreeOptions::new("root", item, spoken_name, |item| item.children.clone())
    });

    let prev = NodeRef::<leptos::html::Button>::new();
    let next = NodeRef::<leptos::html::Button>::new();
    let go_to = move |index: usize| {
        position.set(index);
        // Open the folders above the step and give it the tab stop of the tree.
        let id = active.get_untracked();
        for (at, _) in id.match_indices('/') {
            tree.item(&id[..at]).expand();
        }
        tree.item(id).set_focused();
        // The pressed button disables itself at either end, so focus moves to its partner.
        let partner = match index {
            0 => next.get_untracked(),
            index if index == last => prev.get_untracked(),
            _ => None,
        };
        if let Some(partner) = partner {
            let _ = partner.focus();
        }
    };

    let order = move || ORDERS[position.get() / MATCH.len()].0;
    let step = move || item(&active.get());
    let note = move || match step().kind {
        Kind::Step(check, _) => check.note(),
        _ => String::new(),
    };
    let label_id = "c-stepper-20-label";
    view! {
        <div class="@container mx-auto w-full max-w-xl">
            <span id=label_id class="sr-only">
                "Purchase order checks"
            </span>
            <div class="mx-auto flex max-w-72 flex-col gap-6 @lg:max-w-none @lg:flex-row @lg:items-start">
                <Tree tree=tree class="@lg:w-72 @lg:shrink-0" attr:aria-labelledby=label_id>
                    <For each=move || tree.items() key=|item| item.id() let:item>
                        <Row item=item menu_open=menu_open />
                    </For>
                </Tree>
                // A line across while the columns stack, a line between them once side by side.
                <Separator class="@lg:hidden" attr:aria-hidden="true" />
                <Separator orientation=Orientation::Vertical class="hidden @lg:block" attr:aria-hidden="true" />
                <div class="min-w-0 flex-1 px-1.5">
                    <div aria-live="polite" class="flex flex-col gap-1">
                        <p class="text-muted-foreground flex items-center gap-1.5 text-xs">
                            {order}
                            <span aria-hidden="true" class="bg-muted-foreground/40 size-1 shrink-0 rounded-full" />
                            "Step "
                            {move || position.get() % MATCH.len() + 1}
                            " of "
                            {MATCH.len()}
                        </p>
                        <p class="text-sm font-medium">{move || step().name}</p>
                        <p class="text-muted-foreground text-sm">{note}</p>
                    </div>
                    <div class="mt-3 flex flex-wrap justify-start gap-2">
                        <Button
                            variant=ButtonVariant::Outline
                            size=ButtonSize::Sm
                            disabled=Signal::derive(move || position.get() == 0)
                            on:click=move |_| go_to(position.get_untracked() - 1)
                            {..}
                            node_ref=prev
                        >
                            "Previous"
                        </Button>
                        <Button
                            variant=ButtonVariant::Outline
                            size=ButtonSize::Sm
                            disabled=Signal::derive(move || position.get() == last)
                            on:click=move |_| go_to(position.get_untracked() + 1)
                            {..}
                            node_ref=next
                        >
                            "Next"
                        </Button>
                    </div>
                </div>
            </div>
        </div>
    }
}
