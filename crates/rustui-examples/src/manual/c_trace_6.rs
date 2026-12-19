use leptos::html;
use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

const QUERIES: [(&str, u32); 2] =
    [("localStorage session token xss risk", 8), ("httponly cookie spa refresh token", 6)];

/// Titre et domaine ; le numéro de la source est sa place dans la liste.
const SOURCES: [(&str, &str); 4] = [
    ("Session management cheat sheet", "owasp.org"),
    ("Window: localStorage property", "developer.mozilla.org"),
    ("Set-Cookie header", "developer.mozilla.org"),
    ("OAuth 2.0 for browser-based apps", "datatracker.ietf.org"),
];

#[component]
fn Cite(id: usize, #[prop(into)] on_select: Callback<usize>) -> impl IntoView {
    view! {
        <Badge
            render=As::button().attr("type", "button")
            variant=BadgeVariant::Secondary
            radius=BadgeRadius::Full
            attr:aria-label=format!("Source {id}: {}", SOURCES[id - 1].0)
            on:click=move |_| on_select.run(id)
            class="ms-1 cursor-pointer align-middle"
        >
            {id}
        </Badge>
    }
}

#[component]
pub fn CTrace6() -> impl IntoView {
    let is_open = RwSignal::new(false);
    let cited = RwSignal::new(None::<usize>);
    let links = [(); SOURCES.len()].map(|()| NodeRef::<html::A>::new());
    // La liste n'est rendue qu'une fois dépliée : le focus attend une image.
    let show_source = move |id: usize| {
        is_open.set(true);
        cited.set(Some(id));
        request_animation_frame(move || {
            if let Some(link) = links[id - 1].get_untracked() {
                let _ = link.focus();
            }
        });
    };
    let query = |(query, results): (&'static str, u32)| {
        view! {
            <TraceLine>
                <TraceTitle>{query}</TraceTitle>
                <TraceDescription>{results} " results"</TraceDescription>
            </TraceLine>
        }
    };
    let source = move |(id, (title, domain)): (usize, (&'static str, &'static str))| {
        view! {
            <a node_ref=links[id - 1] href="#" target="_blank" rel="noreferrer" on:blur=move |_| cited.set(None)>
                <TraceLine>
                    <TraceTitle>
                        <span class=move || if cited.get() == Some(id) { "text-foreground" } else { "" }>
                            {id} ". " {title}
                        </span>
                        <span class="sr-only">" (opens in a new tab)"</span>
                    </TraceTitle>
                    <TraceDescription>{domain}</TraceDescription>
                    <TraceIcon>
                        <Icon icon=lucide::ARROW_UP_RIGHT_ICON />
                    </TraceIcon>
                </TraceLine>
            </a>
        }
    };
    view! {
        <div class="flex w-full max-w-md flex-col gap-4 text-sm">
            <Trace>
                <TraceCollapsible>
                    <TraceCollapsibleTrigger>
                        <TraceLine>
                            <TraceIcon>
                                <Icon icon=lucide::SEARCH_ICON />
                            </TraceIcon>
                            <TraceTitle>"Searched the web " {QUERIES.len()} " times"</TraceTitle>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>
                        <Trace>{QUERIES.map(query).collect_view()}</Trace>
                    </TraceCollapsibleContent>
                </TraceCollapsible>
                <TraceCollapsible open=is_open on_open_change=move |next| is_open.set(next)>
                    <TraceCollapsibleTrigger>
                        <TraceLine>
                            <TraceIcon>
                                <Icon icon=lucide::GLOBE_ICON />
                            </TraceIcon>
                            <TraceTitle>"Read " {SOURCES.len()} " sources"</TraceTitle>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>
                        <Trace>{(1..).zip(SOURCES).map(source).collect_view()}</Trace>
                    </TraceCollapsibleContent>
                </TraceCollapsible>
            </Trace>
            <p class="leading-relaxed text-pretty">
                "No. Any XSS bug can read it" <Cite id=1 on_select=show_source /> <Cite id=2 on_select=show_source />
                ". Use an HttpOnly cookie" <Cite id=3 on_select=show_source /> " and keep access tokens in memory"
                <Cite id=4 on_select=show_source /> "."
            </p>
        </div>
    }
}
