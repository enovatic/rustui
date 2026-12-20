use leptos::html;
use leptos::prelude::*;
use rustui::icons::{IconData, lucide};
use rustui::*;
use std::time::Duration;

#[derive(Clone, Copy)]
struct Lookup {
    /// Intitulé avant, pendant et après la recherche.
    titles: [&'static str; 3],
    finding: &'static str,
    href: Option<&'static str>,
    icon: IconData,
}

const LOOKUPS: [Lookup; 3] = [
    Lookup {
        titles: ["Look up order #48213", "Looking up order #48213", "Looked up order #48213"],
        finding: "Shipped Oct 9",
        href: Some("#"),
        icon: lucide::PACKAGE_ICON,
    },
    Lookup {
        titles: [
            "Check carrier tracking for 1Z84F0",
            "Checking carrier tracking for 1Z84F0",
            "Checked carrier tracking for 1Z84F0",
        ],
        finding: "Held at Louisville hub",
        href: None,
        icon: lucide::TRUCK_ICON,
    },
    Lookup {
        titles: ["Read the late delivery policy", "Reading the late delivery policy", "Read the late delivery policy"],
        finding: "Section 4.2",
        href: Some("#"),
        icon: lucide::BOOK_OPEN_ICON,
    },
];

const DRAFTS: [&str; 2] = [
    "Hi Dana, your order is held in Louisville until Friday. I've refunded your $12 shipping.",
    "Hi Dana, a carrier delay holds your order until Friday. Your $12 shipping is refunded.",
];

#[component]
pub fn CTrace7() -> impl IntoView {
    let draft = RwSignal::new(0);
    // Recherches finies dans la passe en cours ; toutes, quand rien ne tourne.
    let finished = RwSignal::new(LOOKUPS.len());
    let steps_open = RwSignal::new(None::<bool>);
    let is_inserted = RwSignal::new(false);
    let is_busy = Memo::new(move |_| finished.get() < LOOKUPS.len());
    let status_ref = NodeRef::<html::P>::new();
    Effect::new(move |_| {
        let next = finished.get() + 1;
        if next <= LOOKUPS.len()
            && let Ok(timer) = set_timeout_with_handle(move || finished.set(next), Duration::from_millis(700))
        {
            on_cleanup(move || timer.clear());
        }
    });
    // Les deux boutons se désactivent pendant la passe : le focus passe à la ligne d'état.
    let on_regenerate = move |_| {
        if let Some(status) = status_ref.get_untracked() {
            let _ = status.focus();
        }
        is_inserted.set(false);
        steps_open.set(None);
        finished.set(0);
        draft.update(|draft| *draft = (*draft + 1) % DRAFTS.len());
    };
    let row = move |(index, lookup): (usize, Lookup)| {
        let Lookup { titles, finding, href, icon } = lookup;
        let state = Memo::new(move |_| match finished.get() {
            finished if index < finished => 2,
            finished if index == finished => 1,
            _ => 0,
        });
        move || {
            let state = state.get();
            let status = [Some(TraceLineStatus::Pending), Some(TraceLineStatus::Running), None][state];
            let line = view! {
                <TraceLine status=Signal::stored(status)>
                    <TraceIcon>
                        <Icon icon=icon />
                    </TraceIcon>
                    <TraceTitle>{titles[state]}</TraceTitle>
                    {(state == 2).then(|| view! { <TraceDescription>{finding}</TraceDescription> })}
                </TraceLine>
            }
            .into_any();
            // Seule une recherche finie, avec une fiche derrière elle, mène quelque part.
            match href.filter(|_| state == 2) {
                Some(href) => view! { <a href=href>{line}</a> }.into_any(),
                None => line,
            }
        }
    };
    let reply = move || {
        if is_busy.get() {
            return view! {
                <TraceLine status=TraceLineStatus::Pending>
                    <TraceIcon>
                        <Icon icon=lucide::SPARKLES_ICON />
                    </TraceIcon>
                    <TraceTitle>"Draft a reply to Dana"</TraceTitle>
                </TraceLine>
            }
            .into_any();
        }
        let text = DRAFTS[draft.get()];
        view! {
            <TraceCollapsible default_open=true>
                <TraceCollapsibleTrigger>
                    <TraceLine>
                        <TraceIcon>
                            <Icon icon=lucide::SPARKLES_ICON />
                        </TraceIcon>
                        <TraceTitle>"Drafted a reply to Dana"</TraceTitle>
                    </TraceLine>
                </TraceCollapsibleTrigger>
                <TraceCollapsibleContent>
                    <p class="text-foreground text-pretty">{text}</p>
                </TraceCollapsibleContent>
            </TraceCollapsible>
        }
        .into_any()
    };
    let total = LOOKUPS.len();
    view! {
        <div class="flex w-full max-w-md flex-col gap-4 text-sm">
            <Trace>
                // Dépliée pendant la passe, repliée ensuite ; un clic l'emporte toujours.
                <TraceCollapsible
                    open=Signal::derive(move || steps_open.get().unwrap_or_else(|| is_busy.get()))
                    on_open_change=move |next| steps_open.set(Some(next))
                >
                    <TraceCollapsibleTrigger>
                        <TraceLine status=Signal::derive(move || is_busy.get().then_some(TraceLineStatus::Running))>
                            <TraceIcon>
                                <Icon icon=lucide::SEARCH_ICON />
                            </TraceIcon>
                            <TraceTitle>
                                {move || {
                                    if is_busy.get() { "Checking the order" } else { "Checked the order and policy" }
                                }}
                            </TraceTitle>
                            <TraceDescription>
                                {move || match finished.get() {
                                    finished if finished < total => format!("{finished} of {total}"),
                                    _ => format!("{total} lookups"),
                                }}
                            </TraceDescription>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>
                        <Trace>{LOOKUPS.into_iter().enumerate().map(row).collect_view()}</Trace>
                    </TraceCollapsibleContent>
                </TraceCollapsible>
                {reply}
            </Trace>
            <div class="flex items-center gap-2">
                <Button size=ButtonSize::Sm disabled=is_busy on:click=move |_| is_inserted.set(true)>
                    "Insert reply"
                </Button>
                <Button
                    size=ButtonSize::Sm
                    variant=ButtonVariant::Outline
                    disabled=is_busy
                    on:click=on_regenerate
                >
                    "Regenerate"
                </Button>
                <p
                    node_ref=status_ref
                    role="status"
                    tabindex="-1"
                    class="text-muted-foreground ml-auto text-xs outline-none"
                >
                    {move || match (is_busy.get(), is_inserted.get()) {
                        (true, _) => Some("Drafting a new reply"),
                        (_, true) => Some("Added to the composer"),
                        _ => None,
                    }}
                </p>
            </div>
        </div>
    }
}
