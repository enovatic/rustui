use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

fn space_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::BOOK_ICON class="size-4" /> })
}

fn folder_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::FOLDER_ICON class="size-4" /> })
}

fn spaces() -> Vec<CascaderNode> {
    vec![
        CascaderNode::new("engineering", "Engineering").icon(space_icon()).children([
            CascaderNode::new("engineering.rfcs", "RFCs").icon(folder_icon()),
            CascaderNode::new("engineering.runbooks", "Runbooks").icon(folder_icon()).keywords(["oncall"]),
            CascaderNode::new("engineering.postmortems", "Postmortems").icon(folder_icon()),
            CascaderNode::new("engineering.architecture", "Architecture").icon(folder_icon()),
        ]),
        CascaderNode::new("design", "Design").icon(space_icon()).children([
            CascaderNode::new("design.system", "Design system").icon(folder_icon()),
            CascaderNode::new("design.research", "Research").icon(folder_icon()),
            CascaderNode::new("design.brand", "Brand").icon(folder_icon()),
        ]),
        CascaderNode::new("product", "Product").icon(space_icon()).children([
            CascaderNode::new("product.roadmap", "Roadmap").icon(folder_icon()),
            CascaderNode::new("product.specs", "Specs").icon(folder_icon()),
            CascaderNode::new("product.launches", "Launch plans").icon(folder_icon()),
        ]),
        CascaderNode::new("marketing", "Marketing").icon(space_icon()).children([
            CascaderNode::new("marketing.campaigns", "Campaigns").icon(folder_icon()),
            CascaderNode::new("marketing.calendar", "Content calendar").icon(folder_icon()),
            CascaderNode::new("marketing.seo", "Search").icon(folder_icon()),
        ]),
        CascaderNode::new("sales", "Sales").icon(space_icon()).children([
            CascaderNode::new("sales.playbooks", "Playbooks").icon(folder_icon()),
            CascaderNode::new("sales.pricing", "Pricing").icon(folder_icon()),
            CascaderNode::new("sales.stories", "Customer stories").icon(folder_icon()),
        ]),
        CascaderNode::new("support", "Support").icon(space_icon()).children([
            CascaderNode::new("support.macros", "Macros").icon(folder_icon()),
            CascaderNode::new("support.escalations", "Escalations").icon(folder_icon()),
            CascaderNode::new("support.known-issues", "Known issues").icon(folder_icon()),
        ]),
        CascaderNode::new("people", "People").icon(space_icon()).children([
            CascaderNode::new("people.handbook", "Handbook").icon(folder_icon()).keywords(["policy"]),
            CascaderNode::new("people.onboarding", "Onboarding").icon(folder_icon()),
            CascaderNode::new("people.reviews", "Reviews").icon(folder_icon()),
        ]),
        CascaderNode::new("finance", "Finance").icon(space_icon()).children([
            CascaderNode::new("finance.budgets", "Budgets").icon(folder_icon()),
            CascaderNode::new("finance.forecasts", "Forecasts").icon(folder_icon()),
            CascaderNode::new("finance.invoices", "Invoices").icon(folder_icon()),
        ]),
        CascaderNode::new("legal", "Legal").icon(space_icon()).children([
            CascaderNode::new("legal.contracts", "Contracts").icon(folder_icon()),
            CascaderNode::new("legal.compliance", "Compliance").icon(folder_icon()),
            CascaderNode::new("legal.trademarks", "Trademarks").icon(folder_icon()),
        ]),
        CascaderNode::new("personal", "Personal").icon(space_icon()).children([
            CascaderNode::new("personal.drafts", "Drafts").icon(folder_icon()),
            CascaderNode::new("personal.scratch", "Scratchpad").icon(folder_icon()),
        ]),
    ]
}

const RECENT_LIMIT: usize = 3;

/// Espace et nom complet d'un dossier.
fn destination(value: &str) -> Option<(String, String)> {
    spaces().into_iter().find_map(|space| {
        let folder = space.children.iter().find(|folder| folder.value == value)?;
        Some((space.value.clone(), format!("{} / {}", space.label, folder.label)))
    })
}

#[component]
fn DestinationItems(#[prop(into)] recent_count: Signal<usize>) -> impl IntoView {
    let state = use_cascader_state();
    move || {
        let rendered = state.rendered_items();
        let size = rendered.len();
        let show_path = state.deep_results();
        let row = move |(index, node): (usize, CascaderNode)| {
            view! { <CascaderItem node=node show_path=show_path set_size=size pos_in_set=index + 1 /> }
        };
        if state.current_parent().is_some() || !state.query().is_empty() {
            return rendered.into_iter().enumerate().map(row).collect_view().into_any();
        }
        let recent = recent_count.get().min(size);
        let mut rows = rendered.into_iter().enumerate();
        let first: Vec<_> = rows.by_ref().take(recent).collect();
        let rest: Vec<_> = rows.collect();
        // Le groupe porte le nom : la suite est annoncée « Recently used, groupe ».
        view! {
            <CascaderGroup>
                <CascaderLabel>"Recently used"</CascaderLabel>
                {first.into_iter().map(row).collect_view()}
            </CascaderGroup>
            <CascaderSeparator />
            <CascaderGroup>
                <CascaderLabel>"All spaces"</CascaderLabel>
                {rest.into_iter().map(row).collect_view()}
            </CascaderGroup>
        }
        .into_any()
    }
}

#[component]
pub fn CCascader14() -> impl IntoView {
    let value = RwSignal::new(String::new());
    let recent = RwSignal::new(vec!["product".to_string(), "engineering".to_string(), "design".to_string()]);
    let log = RwSignal::new(String::new());
    // Les espaces récents passent en tête, dans l'ordre de leur dernier usage.
    let items = Signal::derive(move || {
        let all = spaces();
        let recent = recent.get();
        let pinned = recent.iter().filter_map(|entry| all.iter().find(|space| &space.value == entry).cloned());
        let rest = all.iter().filter(|space| !recent.contains(&space.value)).cloned();
        pinned.chain(rest).collect::<Vec<_>>()
    });
    let on_change = move |next: String| {
        value.set(next.clone());
        let Some((space, name)) = destination(&next) else {
            return;
        };
        recent.update(|recent| {
            recent.retain(|entry| entry != &space);
            recent.insert(0, space);
            recent.truncate(RECENT_LIMIT);
        });
        log.set(format!("Moved to {name}"));
    };
    view! {
        <div class="flex w-full flex-col items-center gap-3 p-4">
            <Cascader
                items=items
                value=value
                on_value_change=on_change
                reveal_selected=false
                search_scope=CascaderSearchScope::Deep
            >
                <CascaderTrigger
                    attr:aria-label="Destination"
                    render=button_as(ButtonVariant::Outline, ButtonSize::Default)
                        .with_class("w-72 justify-between gap-2 font-normal")
                >
                    <CascaderValue placeholder="Move page to" max_segments=2 />
                </CascaderTrigger>
                <CascaderContent class="w-72">
                    <CascaderPanel>
                        <CascaderNav>
                            <CascaderInput placeholder="Search spaces and folders..." />
                        </CascaderNav>
                        <CascaderBreadcrumb />
                        <CascaderEmpty />
                        <CascaderList>
                            <DestinationItems recent_count=Signal::derive(move || recent.with(Vec::len)) />
                        </CascaderList>
                        <CascaderStatus />
                    </CascaderPanel>
                </CascaderContent>
            </Cascader>
            <p class="text-muted-foreground min-h-4 text-xs" role="status">
                {move || Some(log.get()).filter(|log| !log.is_empty())}
            </p>
        </div>
    }
}
