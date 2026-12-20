use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;
use std::sync::Arc;

#[derive(Clone, Copy)]
enum Kind {
    Video,
    Audio,
    Article,
}

struct Media {
    kind: Kind,
    /// Durée d'une vidéo ou d'un audio, temps de lecture d'un article.
    length: &'static str,
}

// Une teinte par bibliothèque, posée sur le pictogramme et ses tracés pour que la surbrillance ne la repeigne pas.
fn library_tile(glyph: rustui::icons::IconData, class: &'static str) -> ViewFn {
    ViewFn::from(move || {
        view! {
            <IconTile variant=IconTileVariant::Outline size=IconTileSize::Xs>
                <Icon icon=glyph class=class />
            </IconTile>
        }
    })
}

fn collection_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::LAYERS_ICON class="size-4" /> })
}

fn kind_icon(kind: Kind) -> AnyView {
    let glyph = match kind {
        Kind::Video => lucide::VIDEO_ICON,
        Kind::Audio => lucide::HEADPHONES_ICON,
        Kind::Article => lucide::FILE_TEXT_ICON,
    };
    view! { <Icon icon=glyph class="size-4" /> }.into_any()
}

/// Durée en pastille, de la même couleur sur toutes les lignes.
#[component]
fn LengthBadge(#[prop(into, optional)] class: String, children: Children) -> impl IntoView {
    view! {
        <Badge variant=BadgeVariant::InfoOutline class=format!("text-info-foreground! shrink-0 tabular-nums {class}")>
            {children()}
        </Badge>
    }
}

fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.to_lowercase().chars() {
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            out.push(c);
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_string()
}

/// Une collection et ses éléments ; la valeur du parent préfixe celle de chaque enfant.
fn collection(library: &str, name: &str, rows: &[(&'static str, Kind, &'static str)]) -> CascaderNode {
    let value = format!("{library}.{}", slug(name));
    let children = rows.iter().map(|&(title, kind, length)| {
        CascaderNode::new(format!("{value}.{}", slug(title)), title)
            .icon(ViewFn::from(move || kind_icon(kind)))
            .data(Media { kind, length })
    });
    CascaderNode::new(value.clone(), name).icon(collection_icon()).children(children.collect::<Vec<_>>())
}

fn libraries() -> Vec<CascaderNode> {
    use Kind::*;
    vec![
        CascaderNode::new("start", "Getting started")
            .icon(library_tile(
                lucide::ROCKET_ICON,
                "text-sky-600! **:text-sky-600! dark:text-sky-400! dark:**:text-sky-400!",
            ))
            .children([
                collection(
                    "start",
                    "Install and setup",
                    &[
                        ("Install the CLI", Video, "6:12"),
                        ("Your first component", Video, "8:45"),
                        ("Theming in five minutes", Video, "5:30"),
                        ("Framework adapters", Article, "7 min"),
                        ("When installs go wrong", Article, "4 min"),
                    ],
                ),
                collection(
                    "start",
                    "Core concepts",
                    &[
                        ("Anatomy of a primitive", Video, "11:20"),
                        ("Slots and data attributes", Article, "9 min"),
                        ("Composition over props", Video, "14:05"),
                        ("Controlled or uncontrolled", Article, "6 min"),
                        ("Server and client boundaries", Video, "12:38"),
                    ],
                ),
                collection(
                    "start",
                    "Migration guides",
                    &[
                        ("Moving off a legacy kit", Video, "16:40"),
                        ("Codemods in practice", Article, "8 min"),
                        ("Mapping the old tokens", Article, "5 min"),
                        ("Migration office hours", Audio, "42:18"),
                    ],
                ),
            ]),
        CascaderNode::new("design", "Design system")
            .icon(library_tile(
                lucide::PALETTE_ICON,
                "text-violet-600! **:text-violet-600! dark:text-violet-400! dark:**:text-violet-400!",
            ))
            .children([
                collection(
                    "design",
                    "Foundations",
                    &[
                        ("Colour tokens end to end", Video, "13:24"),
                        ("A type scale that survives", Video, "9:58"),
                        ("Spacing and rhythm", Article, "6 min"),
                        ("Elevation without shadows", Article, "7 min"),
                        ("Radius as a system", Video, "7:41"),
                        ("Dark mode by contract", Video, "15:12"),
                    ],
                ),
                collection(
                    "design",
                    "Components in depth",
                    &[
                        ("Buttons are harder than that", Video, "18:30"),
                        ("Forms that forgive", Video, "21:05"),
                        ("Tables at scale", Video, "24:47"),
                        ("Empty states worth reading", Article, "5 min"),
                        ("Spending a motion budget", Article, "8 min"),
                    ],
                ),
                collection(
                    "design",
                    "Critique sessions",
                    &[
                        ("Redesigning the pricing page", Video, "46:12"),
                        ("Dashboard teardown", Video, "38:55"),
                        ("Onboarding critique", Audio, "51:30"),
                        ("Icon set review", Video, "29:14"),
                    ],
                ),
            ]),
        CascaderNode::new("engineering", "Engineering")
            .icon(library_tile(
                lucide::CODE_ICON,
                "text-indigo-600! **:text-indigo-600! dark:text-indigo-400! dark:**:text-indigo-400!",
            ))
            .children([
                collection(
                    "engineering",
                    "Deep dives",
                    &[
                        ("Rendering ten thousand rows", Video, "27:16"),
                        ("The virtualizer, line by line", Video, "33:02"),
                        ("Focus management", Article, "12 min"),
                        ("Portals and layers", Video, "19:48"),
                        ("Hydration mismatches", Article, "9 min"),
                        ("Putting the bundle on a diet", Video, "22:35"),
                    ],
                ),
                collection(
                    "engineering",
                    "Performance clinic",
                    &[
                        ("Profiling a slow page", Video, "31:20"),
                        ("The real cost of :has()", Article, "11 min"),
                        ("Memo, and when not to", Video, "17:44"),
                        ("Streaming and Suspense", Video, "25:09"),
                        ("Cache invalidation, again", Audio, "39:52"),
                    ],
                ),
                collection(
                    "engineering",
                    "Accessibility",
                    &[
                        ("Keyboard maps that work", Video, "20:11"),
                        ("A screen reader run-through", Video, "26:38"),
                        ("Contrast in practice", Article, "7 min"),
                        ("Live regions, quietly", Article, "10 min"),
                        ("Testing with axe", Video, "14:52"),
                    ],
                ),
            ]),
        CascaderNode::new("podcast", "Podcast archive")
            .icon(library_tile(
                lucide::MIC_ICON,
                "text-rose-600! **:text-rose-600! dark:text-rose-400! dark:**:text-rose-400!",
            ))
            .children([
                collection(
                    "podcast",
                    "Season 5",
                    &[
                        ("Systems that outlive their authors", Audio, "49:31"),
                        ("The AI-shaped hole in the workflow", Audio, "55:12"),
                        ("Small teams, large surfaces", Audio, "43:08"),
                        ("What changed about the web", Audio, "51:47"),
                        ("Pricing, two years later", Audio, "46:22"),
                        ("The registry as a product", Audio, "58:19"),
                        ("Designers who ship", Audio, "42:55"),
                        ("Mid-season mailbag", Audio, "37:14"),
                    ],
                ),
                collection(
                    "podcast",
                    "Season 4",
                    &[
                        ("Designing for the one percent case", Audio, "48:12"),
                        ("The registry model", Audio, "52:40"),
                        ("Shipping on a Friday", Audio, "41:05"),
                        ("What Figma cannot tell you", Audio, "57:22"),
                        ("Naming things, again", Audio, "44:18"),
                        ("Open source economics", Audio, "1:02:14"),
                        ("The two-person design team", Audio, "39:47"),
                        ("Migrating a decade of CSS", Audio, "55:03"),
                        ("Accessibility as a default", Audio, "47:36"),
                        ("When to fork a library", Audio, "43:29"),
                        ("Type systems for designers", Audio, "50:58"),
                        ("The cost of a config flag", Audio, "36:41"),
                        ("Documentation nobody reads", Audio, "45:52"),
                        ("Support as product research", Audio, "49:10"),
                        ("Pricing a developer tool", Audio, "1:07:33"),
                        ("Hiring for taste", Audio, "42:26"),
                        ("The last five percent", Audio, "53:47"),
                        ("Building in public", Audio, "46:19"),
                        ("Killing a feature", Audio, "38:54"),
                        ("A year of releases", Audio, "1:12:08"),
                        ("Design reviews that end", Audio, "41:52"),
                        ("The changelog as marketing", Audio, "37:26"),
                        ("Estimating the unknowable", Audio, "44:09"),
                        ("One repo or ten", Audio, "48:33"),
                        ("What versioning teaches you", Audio, "39:41"),
                        ("The interview that failed", Audio, "35:18"),
                        ("Refactors nobody asked for", Audio, "52:04"),
                        ("Reading other people's CSS", Audio, "43:37"),
                        ("The support rota", Audio, "31:55"),
                        ("Designing for the keyboard", Audio, "46:48"),
                        ("A week without meetings", Audio, "29:12"),
                        ("The demo that broke", Audio, "40:26"),
                        ("Selling internal tools", Audio, "45:39"),
                        ("Metrics we stopped tracking", Audio, "38:17"),
                        ("The second product", Audio, "57:41"),
                        ("Writing for engineers", Audio, "42:03"),
                        ("When the roadmap slips", Audio, "36:29"),
                        ("Contractors and continuity", Audio, "44:56"),
                        ("The style guide graveyard", Audio, "33:44"),
                        ("Shipping without a designer", Audio, "50:12"),
                        ("Our worst incident", Audio, "1:04:38"),
                        ("Answering the same question", Audio, "27:31"),
                        ("The tooling we regret", Audio, "46:07"),
                        ("Four seasons in", Audio, "1:09:24"),
                    ],
                ),
                collection(
                    "podcast",
                    "Season 3",
                    &[
                        ("Design tokens, three years on", Audio, "51:44"),
                        ("The support inbox as a roadmap", Audio, "44:02"),
                        ("Componentising a marketing site", Audio, "39:15"),
                        ("Rewrites we regret", Audio, "58:30"),
                        ("Working across time zones", Audio, "40:27"),
                        ("What we got wrong about tables", Audio, "47:51"),
                    ],
                ),
                collection(
                    "podcast",
                    "Season 2",
                    &[
                        ("The first hundred components", Audio, "45:12"),
                        ("Docs as the product", Audio, "39:48"),
                        ("Choosing a licence", Audio, "51:33"),
                        ("When users disagree", Audio, "43:21"),
                        ("The support week from hell", Audio, "47:05"),
                        ("A rewrite we did not do", Audio, "55:40"),
                    ],
                ),
                collection(
                    "podcast",
                    "Season 1",
                    &[
                        ("Why another library", Audio, "38:12"),
                        ("The name we nearly used", Audio, "33:47"),
                        ("Our first contributor", Audio, "41:19"),
                        ("Design debt, day one", Audio, "44:52"),
                        ("Shipping the first release", Audio, "49:26"),
                        ("What we would redo", Audio, "52:38"),
                    ],
                ),
                collection(
                    "podcast",
                    "Bonus interviews",
                    &[
                        ("A maintainer's week", Audio, "33:18"),
                        ("Notes from a design audit", Audio, "28:44"),
                        ("Reading the changelog aloud", Audio, "22:36"),
                        ("Show notes, annotated", Article, "6 min"),
                    ],
                ),
                collection(
                    "podcast",
                    "Live recordings",
                    &[
                        ("Live from the meetup", Audio, "58:44"),
                        ("A recording with questions", Audio, "1:03:27"),
                        ("The unedited take", Audio, "1:14:52"),
                        ("Backstage notes", Article, "5 min"),
                    ],
                ),
                collection(
                    "podcast",
                    "Listener questions",
                    &[
                        ("Questions about theming", Audio, "31:22"),
                        ("Questions about hiring", Audio, "28:47"),
                        ("Questions about pricing", Audio, "34:16"),
                        ("The ones we could not answer", Audio, "26:53"),
                    ],
                ),
                collection(
                    "podcast",
                    "Guest hosts",
                    &[
                        ("A designer takes the mic", Audio, "44:31"),
                        ("An engineer takes the mic", Audio, "47:18"),
                        ("A support lead takes the mic", Audio, "39:52"),
                    ],
                ),
                collection(
                    "podcast",
                    "Show notes",
                    &[
                        ("Season 5, annotated", Article, "7 min"),
                        ("Season 4, annotated", Article, "12 min"),
                        ("Transcript archive", Article, "4 min"),
                    ],
                ),
            ]),
        CascaderNode::new("customers", "Customer stories")
            .icon(library_tile(
                lucide::USERS_ICON,
                "text-emerald-600! **:text-emerald-600! dark:text-emerald-400! dark:**:text-emerald-400!",
            ))
            .children([
                collection(
                    "customers",
                    "Enterprise",
                    &[
                        ("A bank rebuilds its console", Video, "23:40"),
                        ("Rolling out to nine teams", Video, "18:12"),
                        ("Compliance without friction", Article, "9 min"),
                        ("Two design systems, one app", Audio, "44:55"),
                    ],
                ),
                collection(
                    "customers",
                    "Startups",
                    &[
                        ("Zero to launch in five weeks", Video, "15:26"),
                        ("One engineer, forty screens", Video, "12:03"),
                        ("Choosing boring on purpose", Article, "6 min"),
                        ("The first hundred users", Audio, "37:41"),
                    ],
                ),
                collection(
                    "customers",
                    "Agencies",
                    &[
                        ("Reusing a kit across clients", Video, "19:57"),
                        ("Handover that survives", Article, "8 min"),
                        ("Pitching a system, not a page", Audio, "35:12"),
                    ],
                ),
            ]),
        CascaderNode::new("webinars", "Webinars")
            .icon(library_tile(
                lucide::MONITOR_ICON,
                "text-amber-600! **:text-amber-600! dark:text-amber-400! dark:**:text-amber-400!",
            ))
            .children([
                collection(
                    "webinars",
                    "Live builds",
                    &[
                        ("Building a settings page", Video, "58:20"),
                        ("An analytics dashboard", Video, "1:04:37"),
                        ("A checkout, end to end", Video, "1:11:49"),
                        ("Search that feels instant", Video, "47:15"),
                        ("A data grid from scratch", Video, "1:21:06"),
                    ],
                ),
                collection(
                    "webinars",
                    "Office hours",
                    &[
                        ("Ask me anything: theming", Video, "52:03"),
                        ("Ask me anything: forms", Video, "49:28"),
                        ("Ask me anything: performance", Video, "55:14"),
                        ("Questions we keep getting", Article, "7 min"),
                    ],
                ),
                collection(
                    "webinars",
                    "Partner sessions",
                    &[
                        ("Deploying at the edge", Video, "41:32"),
                        ("Auth without the tears", Video, "38:09"),
                        ("Analytics you can trust", Video, "36:44"),
                    ],
                ),
            ]),
        CascaderNode::new("releases", "Release notes")
            .icon(library_tile(
                lucide::MEGAPHONE_ICON,
                "text-fuchsia-600! **:text-fuchsia-600! dark:text-fuchsia-400! dark:**:text-fuchsia-400!",
            ))
            .children([
                collection(
                    "releases",
                    "2026 releases",
                    &[
                        ("v9: the columns rewrite", Video, "9:12"),
                        ("v8.4: motion primitives", Video, "6:48"),
                        ("v8.2: the filters overhaul", Video, "7:55"),
                        ("v8.0: what changed and why", Article, "11 min"),
                        ("Release recap, quarter one", Audio, "26:33"),
                    ],
                ),
                collection(
                    "releases",
                    "2025 releases",
                    &[
                        ("v7: the theming pass", Video, "8:21"),
                        ("v6.5: keyboard everywhere", Video, "5:39"),
                        ("v6: the first data grid", Article, "10 min"),
                        ("A year in changelogs", Audio, "31:07"),
                    ],
                ),
                collection(
                    "releases",
                    "Deprecations",
                    &[
                        ("Leaving the old icon API", Article, "5 min"),
                        ("Retiring the legacy tokens", Article, "6 min"),
                        ("How we deprecate", Video, "12:44"),
                    ],
                ),
            ]),
        CascaderNode::new("labs", "Labs")
            .icon(library_tile(
                lucide::SPARKLES_ICON,
                "text-cyan-600! **:text-cyan-600! dark:text-cyan-400! dark:**:text-cyan-400!",
            ))
            .children([
                collection(
                    "labs",
                    "Prompting for UI",
                    &[
                        ("Describing a layout precisely", Video, "16:08"),
                        ("Prompts that survive a refactor", Article, "8 min"),
                        ("Generating a theme", Video, "13:52"),
                        ("Where generation stops", Audio, "34:26"),
                    ],
                ),
                collection(
                    "labs",
                    "Agent workflows",
                    &[
                        ("An agent that reads the registry", Video, "24:19"),
                        ("Guardrails for generated code", Article, "12 min"),
                        ("Reviewing what a model wrote", Video, "21:33"),
                        ("Tooling notes", Article, "5 min"),
                    ],
                ),
                collection(
                    "labs",
                    "Evaluations",
                    &[
                        ("Scoring a generated screen", Video, "18:47"),
                        ("Building a taste rubric", Article, "9 min"),
                        ("What we measure, and why", Audio, "29:58"),
                    ],
                ),
            ]),
        CascaderNode::new("courses", "Courses")
            .icon(library_tile(
                lucide::BOOK_ICON,
                "text-orange-600! **:text-orange-600! dark:text-orange-400! dark:**:text-orange-400!",
            ))
            .children([
                collection(
                    "courses",
                    "Beginner track",
                    &[
                        ("What a component library is for", Video, "10:24"),
                        ("Reading the docs", Article, "5 min"),
                        ("Your first screen", Video, "17:52"),
                        ("Layout without fighting it", Video, "14:31"),
                        ("Forms, gently", Video, "19:06"),
                    ],
                ),
                collection(
                    "courses",
                    "Intermediate track",
                    &[
                        ("Composing three primitives", Video, "22:14"),
                        ("State that survives a refactor", Article, "11 min"),
                        ("Theming a whole app", Video, "26:48"),
                        ("Testing what users do", Video, "20:37"),
                    ],
                ),
                collection(
                    "courses",
                    "Advanced track",
                    &[
                        ("Writing your own primitive", Video, "34:52"),
                        ("Headless, but not hostile", Article, "13 min"),
                        ("Publishing to a registry", Video, "28:19"),
                        ("Maintaining a fork", Audio, "41:22"),
                    ],
                ),
                collection(
                    "courses",
                    "Course clinics",
                    &[
                        ("Homework review, week one", Video, "24:05"),
                        ("Homework review, week two", Video, "22:48"),
                        ("Common mistakes", Article, "8 min"),
                    ],
                ),
            ]),
        CascaderNode::new("workshops", "Workshops")
            .icon(library_tile(
                lucide::WRENCH_ICON,
                "text-teal-600! **:text-teal-600! dark:text-teal-400! dark:**:text-teal-400!",
            ))
            .children([
                collection(
                    "workshops",
                    "Hands-on: theming",
                    &[
                        ("Setting up the tokens", Video, "18:22"),
                        ("Two brands, one build", Video, "25:14"),
                        ("Worksheet and answers", Article, "9 min"),
                    ],
                ),
                collection(
                    "workshops",
                    "Hands-on: data",
                    &[
                        ("A grid you can maintain", Video, "31:47"),
                        ("Server pagination, honestly", Video, "27:33"),
                        ("Filters people can read", Video, "21:16"),
                        ("Exercise notes", Article, "7 min"),
                    ],
                ),
                collection(
                    "workshops",
                    "Hands-on: motion",
                    &[
                        ("Timing that feels right", Video, "16:44"),
                        ("Motion that respects settings", Article, "6 min"),
                        ("Critique of the exercises", Audio, "33:05"),
                    ],
                ),
            ]),
        CascaderNode::new("templates", "Templates")
            .icon(library_tile(
                lucide::LAYOUT_TEMPLATE_ICON,
                "text-purple-600! **:text-purple-600! dark:text-purple-400! dark:**:text-purple-400!",
            ))
            .children([
                collection(
                    "templates",
                    "Dashboards",
                    &[
                        ("Tour of the admin template", Video, "19:38"),
                        ("Wiring it to your data", Video, "24:12"),
                        ("What to delete first", Article, "6 min"),
                    ],
                ),
                collection(
                    "templates",
                    "Marketing sites",
                    &[
                        ("The landing page template", Video, "15:47"),
                        ("Blog and docs together", Video, "21:29"),
                        ("Swapping the brand", Article, "5 min"),
                    ],
                ),
                collection(
                    "templates",
                    "Application shells",
                    &[
                        ("The auth flow, end to end", Video, "29:52"),
                        ("Settings that scale", Video, "18:07"),
                        ("Shell teardown", Audio, "36:14"),
                    ],
                ),
            ]),
        CascaderNode::new("security", "Security notes")
            .icon(library_tile(
                lucide::SHIELD_CHECK_ICON,
                "text-green-600! **:text-green-600! dark:text-green-400! dark:**:text-green-400!",
            ))
            .children([
                collection(
                    "security",
                    "Threat models",
                    &[
                        ("Trust boundaries in a UI", Video, "23:11"),
                        ("What a client cannot enforce", Article, "10 min"),
                        ("Reviewing a third-party widget", Video, "17:26"),
                    ],
                ),
                collection(
                    "security",
                    "Practices",
                    &[
                        ("Handling tokens in the browser", Video, "20:44"),
                        ("Content security policy, calmly", Article, "12 min"),
                        ("Dependency hygiene", Video, "15:33"),
                        ("Audit walkthrough", Audio, "38:47"),
                    ],
                ),
                collection(
                    "security",
                    "Incident reading",
                    &[
                        ("Anatomy of a supply chain hit", Article, "14 min"),
                        ("The morning after a leak", Audio, "42:09"),
                    ],
                ),
            ]),
        CascaderNode::new("community", "Community")
            .icon(library_tile(
                lucide::MESSAGE_CIRCLE_ICON,
                "text-pink-600! **:text-pink-600! dark:text-pink-400! dark:**:text-pink-400!",
            ))
            .children([
                collection(
                    "community",
                    "Show and tell",
                    &[
                        ("Built in a weekend", Video, "12:36"),
                        ("A design system for one", Video, "16:52"),
                        ("The gallery, quarter one", Article, "5 min"),
                    ],
                ),
                collection(
                    "community",
                    "Contributor guides",
                    &[
                        ("Your first pull request", Video, "14:18"),
                        ("How review works here", Article, "7 min"),
                        ("Issue triage, live", Video, "26:41"),
                    ],
                ),
                collection(
                    "community",
                    "Meetups",
                    &[
                        ("Berlin, spring", Video, "47:22"),
                        ("Remote meetup, June", Video, "51:08"),
                        ("Lightning talks", Video, "33:56"),
                    ],
                ),
            ]),
        CascaderNode::new("playbooks", "Playbooks")
            .icon(library_tile(
                lucide::COMPASS_ICON,
                "text-yellow-600! **:text-yellow-600! dark:text-yellow-400! dark:**:text-yellow-400!",
            ))
            .children([
                collection(
                    "playbooks",
                    "Rollout",
                    &[
                        ("Piloting with one team", Article, "9 min"),
                        ("Winning over the sceptics", Audio, "34:41"),
                        ("Measuring adoption", Video, "18:59"),
                    ],
                ),
                collection(
                    "playbooks",
                    "Governance",
                    &[
                        ("Who owns a component", Article, "8 min"),
                        ("Requesting a new primitive", Video, "13:24"),
                        ("Deprecating with notice", Article, "6 min"),
                    ],
                ),
                collection(
                    "playbooks",
                    "Handbooks",
                    &[
                        ("The design system handbook", Article, "21 min"),
                        ("Engineering handbook", Article, "18 min"),
                        ("Onboarding in a week", Video, "25:37"),
                    ],
                ),
            ]),
        CascaderNode::new("support", "Support clinic")
            .icon(library_tile(
                lucide::LIFE_BUOY_ICON,
                "text-blue-600! **:text-blue-600! dark:text-blue-400! dark:**:text-blue-400!",
            ))
            .children([
                collection(
                    "support",
                    "Common issues",
                    &[
                        ("Styles that never apply", Video, "11:42"),
                        ("The hydration warning", Article, "6 min"),
                        ("Why the popup is behind", Video, "9:17"),
                        ("Fonts loading twice", Article, "4 min"),
                    ],
                ),
                collection(
                    "support",
                    "Debug walkthroughs",
                    &[
                        ("Reading a stack trace", Video, "22:53"),
                        ("Bisecting a broken upgrade", Video, "19:31"),
                        ("A live debugging session", Audio, "45:26"),
                    ],
                ),
                collection(
                    "support",
                    "Ask the team",
                    &[
                        ("Office hours, week 12", Audio, "39:14"),
                        ("Office hours, week 13", Audio, "41:37"),
                        ("Answers we reuse", Article, "7 min"),
                    ],
                ),
            ]),
        CascaderNode::new("research", "Research")
            .icon(library_tile(
                lucide::FLASK_CONICAL_ICON,
                "text-lime-600! **:text-lime-600! dark:text-lime-400! dark:**:text-lime-400!",
            ))
            .children([
                collection(
                    "research",
                    "Usability studies",
                    &[
                        ("Five users, one form", Video, "28:44"),
                        ("Testing a data grid", Video, "32:19"),
                        ("What the recordings showed", Article, "11 min"),
                    ],
                ),
                collection(
                    "research",
                    "Benchmarks",
                    &[
                        ("Bundle size across kits", Article, "13 min"),
                        ("Interaction latency, measured", Video, "24:07"),
                        ("Method notes", Article, "8 min"),
                    ],
                ),
                collection(
                    "research",
                    "Field notes",
                    &[
                        ("A week with the CLI", Article, "9 min"),
                        ("Watching a team migrate", Audio, "37:52"),
                        ("Notes from support tickets", Article, "6 min"),
                    ],
                ),
            ]),
    ]
}

#[component]
fn MediaValue() -> impl IntoView {
    let selection = use_cascader_selection();
    move || {
        let Some(first) = selection.first() else {
            return view! { <span class="text-muted-foreground">"Select an item to feature"</span> }.into_any();
        };
        let collection = selection.first_path().get(1).map(|node| node.label.clone());
        let media = first.data_as::<Media>();
        let (kind, length) = (media.map(|media| media.kind), media.map(|media| media.length));
        view! {
            <span class="flex min-w-0 flex-1 items-center gap-2">
                <span class="shrink-0">{kind.map(kind_icon)}</span>
                <span class="min-w-0 truncate font-medium">{first.label.clone()}</span>
                <span class="text-muted-foreground min-w-0 truncate text-xs">{collection}</span>
                <LengthBadge class="ms-auto">{length}</LengthBadge>
            </span>
        }
        .into_any()
    }
}

#[component]
pub fn CCascader13() -> impl IntoView {
    let value = RwSignal::new(String::new());
    // Les branches gardent le libellé par défaut : elles montrent déjà un nombre d'éléments.
    let render_label: CascaderItemView = Arc::new(|node, state| {
        if state.branch {
            return None;
        }
        let length = node.data_as::<Media>().map(|media| media.length);
        Some(
            view! {
                <span class="flex w-full min-w-0 items-center gap-2">
                    <span class="min-w-0 flex-1 truncate text-start">{node.label.clone()}</span>
                    <LengthBadge>{length}</LengthBadge>
                </span>
            }
            .into_any(),
        )
    });
    view! {
        <div class="flex w-full flex-col items-center gap-3 self-start px-4 pt-6 pb-4">
            <div class="w-full max-w-sm">
                <Cascader
                    mode=CascaderMode::Columns
                    items=libraries()
                    value=value
                    on_value_change=move |next| value.set(next)
                    render_label=render_label
                >
                    <CascaderTrigger
                        attr:aria-label="Featured media"
                        render=button_as(ButtonVariant::Outline, ButtonSize::Default)
                            .with_class("w-full justify-between gap-2 font-normal")
                    >
                        <MediaValue />
                    </CascaderTrigger>
                    <CascaderContent class="w-auto min-w-0">
                        <CascaderPanel>
                            <CascaderNav>
                                <CascaderInput placeholder="Search this column..." />
                            </CascaderNav>
                            // Trois colonnes côte à côte s'accordent sur une hauteur ; chacune défile à l'intérieur.
                            <CascaderColumns column_width="240px" max_height="288px" />
                            <CascaderStatus />
                        </CascaderPanel>
                    </CascaderContent>
                </Cascader>
            </div>
        </div>
    }
}
