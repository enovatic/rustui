use leptos::prelude::*;
use rustui::icons::{IconData, lucide};
use rustui::*;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq)]
enum Account {
    Travel,
    Software,
    Marketing,
    People,
    Workplace,
    Hardware,
    Services,
    Logistics,
}

impl Account {
    fn of(value: &str) -> Option<Self> {
        Some(match value.split('.').next()? {
            "travel" => Self::Travel,
            "software" => Self::Software,
            "marketing" => Self::Marketing,
            "people" => Self::People,
            "workplace" => Self::Workplace,
            "hardware" => Self::Hardware,
            "services" => Self::Services,
            "logistics" => Self::Logistics,
            _ => return None,
        })
    }

    fn accent(self) -> (&'static str, IconData) {
        match self {
            Self::Travel => {
                ("text-sky-600! **:text-sky-600! dark:text-sky-400! dark:**:text-sky-400!", lucide::PLANE_ICON)
            }
            Self::Software => (
                "text-indigo-600! **:text-indigo-600! dark:text-indigo-400! dark:**:text-indigo-400!",
                lucide::CODE_ICON,
            ),
            Self::Marketing => (
                "text-fuchsia-600! **:text-fuchsia-600! dark:text-fuchsia-400! dark:**:text-fuchsia-400!",
                lucide::MEGAPHONE_ICON,
            ),
            Self::People => (
                "text-emerald-600! **:text-emerald-600! dark:text-emerald-400! dark:**:text-emerald-400!",
                lucide::USERS_ICON,
            ),
            Self::Workplace => (
                "text-amber-600! **:text-amber-600! dark:text-amber-400! dark:**:text-amber-400!",
                lucide::BUILDING2_ICON,
            ),
            Self::Hardware => (
                "text-violet-600! **:text-violet-600! dark:text-violet-400! dark:**:text-violet-400!",
                lucide::LAPTOP_ICON,
            ),
            Self::Services => (
                "text-teal-600! **:text-teal-600! dark:text-teal-400! dark:**:text-teal-400!",
                lucide::BRIEFCASE_BUSINESS_ICON,
            ),
            Self::Logistics => {
                ("text-rose-600! **:text-rose-600! dark:text-rose-400! dark:**:text-rose-400!", lucide::TRUCK_ICON)
            }
        }
    }
}

struct Ledger {
    code: &'static str,
}

// La tuile choisie se marque d'elle-même, puisque la coche de la ligne est retirée.
const TILE_SELECTED_CLASS: &str = "in-data-[selected]:border-current/45! in-data-[selected]:bg-current/10! in-data-[selected]:ring-2 in-data-[selected]:ring-current/25";

fn account_tile(account: Account, size: IconTileSize, class: &'static str) -> impl IntoView {
    let (hue, glyph) = account.accent();
    view! {
        <IconTile variant=IconTileVariant::Outline size=size class=cn!(hue, class)>
            <Icon icon=glyph />
        </IconTile>
    }
}

// Toute la branche d'un compte porte sa tuile.
fn account(name: Account, mut node: CascaderNode) -> CascaderNode {
    node.icon = Some(ViewFn::from(move || account_tile(name, IconTileSize::Sm, TILE_SELECTED_CLASS)));
    node.children = node.children.into_iter().map(|child| account(name, child)).collect();
    node
}

fn accounts() -> Vec<CascaderNode> {
    vec![
        account(
            Account::Travel,
            CascaderNode::new("travel", "Travel").description("$38,900").data(Ledger { code: "6100" }).children([
                CascaderNode::new("travel.airfare", "Airfare")
                    .description("$19,480")
                    .data(Ledger { code: "6110" })
                    .children([
                        CascaderNode::new("travel.airfare.domestic", "Domestic")
                            .description("$6,400")
                            .data(Ledger { code: "6111" }),
                        CascaderNode::new("travel.airfare.international", "International")
                            .description("$11,900")
                            .data(Ledger { code: "6112" }),
                        CascaderNode::new("travel.airfare.changes", "Change fees")
                            .description("$1,180")
                            .data(Ledger { code: "6113" }),
                    ]),
                CascaderNode::new("travel.lodging", "Lodging")
                    .description("$12,350")
                    .data(Ledger { code: "6120" })
                    .children([
                        CascaderNode::new("travel.lodging.hotels", "Hotels")
                            .description("$9,240")
                            .data(Ledger { code: "6121" }),
                        CascaderNode::new("travel.lodging.rentals", "Short-term rentals")
                            .description("$3,110")
                            .data(Ledger { code: "6122" }),
                    ]),
                CascaderNode::new("travel.ground", "Ground transport")
                    .description("$7,070")
                    .data(Ledger { code: "6130" })
                    .children([
                        CascaderNode::new("travel.ground.rideshare", "Rideshare")
                            .description("$2,860")
                            .data(Ledger { code: "6131" }),
                        CascaderNode::new("travel.ground.rail", "Rail")
                            .description("$1,940")
                            .data(Ledger { code: "6132" }),
                        CascaderNode::new("travel.ground.rental", "Car rental")
                            .description("$2,270")
                            .data(Ledger { code: "6133" }),
                    ]),
            ]),
        ),
        account(
            Account::Software,
            CascaderNode::new("software", "Software").description("$22,230").data(Ledger { code: "6200" }).children([
                CascaderNode::new("software.design", "Design tools")
                    .description("$4,320")
                    .data(Ledger { code: "6210" }),
                CascaderNode::new("software.developer", "Developer tools")
                    .description("$11,760")
                    .data(Ledger { code: "6220" }),
                CascaderNode::new("software.analytics", "Analytics")
                    .description("$6,150")
                    .data(Ledger { code: "6230" }),
            ]),
        ),
        account(
            Account::Marketing,
            CascaderNode::new("marketing", "Marketing").description("$58,570").data(Ledger { code: "6300" }).children(
                [
                    CascaderNode::new("marketing.ads", "Paid advertising")
                        .description("$35,350")
                        .data(Ledger { code: "6310" })
                        .children([
                            CascaderNode::new("marketing.ads.search", "Search")
                                .description("$18,400")
                                .data(Ledger { code: "6311" }),
                            CascaderNode::new("marketing.ads.social", "Social")
                                .description("$12,650")
                                .data(Ledger { code: "6312" }),
                            CascaderNode::new("marketing.ads.display", "Display")
                                .description("$4,300")
                                .data(Ledger { code: "6313" }),
                        ]),
                    CascaderNode::new("marketing.events", "Events")
                        .description("$15,800")
                        .data(Ledger { code: "6320" })
                        .children([
                            CascaderNode::new("marketing.events.conferences", "Conferences")
                                .description("$9,800")
                                .data(Ledger { code: "6321" }),
                            CascaderNode::new("marketing.events.sponsorships", "Sponsorships")
                                .description("$6,000")
                                .data(Ledger { code: "6322" }),
                        ]),
                    CascaderNode::new("marketing.content", "Content")
                        .description("$7,420")
                        .data(Ledger { code: "6330" }),
                ],
            ),
        ),
        account(
            Account::People,
            CascaderNode::new("people", "People").description("$279,950").data(Ledger { code: "6400" }).children([
                CascaderNode::new("people.salaries", "Salaries").description("$214,600").data(Ledger { code: "6410" }),
                CascaderNode::new("people.contractors", "Contractors")
                    .description("$38,900")
                    .data(Ledger { code: "6420" }),
                CascaderNode::new("people.benefits", "Benefits").description("$26,450").data(Ledger { code: "6430" }),
            ]),
        ),
        account(
            Account::Workplace,
            CascaderNode::new("workplace", "Workplace").description("$38,020").data(Ledger { code: "6500" }).children(
                [
                    CascaderNode::new("workplace.rent", "Rent").description("$31,200").data(Ledger { code: "6510" }),
                    CascaderNode::new("workplace.utilities", "Utilities")
                        .description("$4,180")
                        .data(Ledger { code: "6520" }),
                    CascaderNode::new("workplace.supplies", "Supplies")
                        .description("$2,640")
                        .data(Ledger { code: "6530" }),
                ],
            ),
        ),
        account(
            Account::Hardware,
            CascaderNode::new("hardware", "Hardware").description("$35,070").data(Ledger { code: "6600" }).children([
                CascaderNode::new("hardware.laptops", "Laptops").description("$24,300").data(Ledger { code: "6610" }),
                CascaderNode::new("hardware.displays", "Displays").description("$7,650").data(Ledger { code: "6620" }),
                CascaderNode::new("hardware.peripherals", "Peripherals")
                    .description("$3,120")
                    .data(Ledger { code: "6630" }),
            ]),
        ),
        account(
            Account::Services,
            CascaderNode::new("services", "Professional services")
                .description("$38,550")
                .data(Ledger { code: "6700" })
                .children([
                    CascaderNode::new("services.legal", "Legal").description("$16,900").data(Ledger { code: "6710" }),
                    CascaderNode::new("services.accounting", "Accounting")
                        .description("$12,400")
                        .data(Ledger { code: "6720" }),
                    CascaderNode::new("services.consulting", "Consulting")
                        .description("$9,250")
                        .data(Ledger { code: "6730" }),
                ]),
        ),
        account(
            Account::Logistics,
            CascaderNode::new("logistics", "Logistics").description("$21,410").data(Ledger { code: "6800" }).children(
                [
                    CascaderNode::new("logistics.freight", "Freight")
                        .description("$12,900")
                        .data(Ledger { code: "6810" }),
                    CascaderNode::new("logistics.courier", "Courier")
                        .description("$5,240")
                        .data(Ledger { code: "6820" }),
                    CascaderNode::new("logistics.packaging", "Packaging")
                        .description("$3,270")
                        .data(Ledger { code: "6830" }),
                ],
            ),
        ),
    ]
}

#[component]
pub fn CCascader20() -> impl IntoView {
    let value = RwSignal::new(String::new());
    let selected_account = move || value.with(|value| if value.is_empty() { None } else { Account::of(value) });
    let render_label: CascaderItemView = Arc::new(|node, state| {
        let weight = if state.selected { "font-semibold" } else { "font-medium" };
        let code = node.data_as::<Ledger>().map(|ledger| ledger.code);
        Some(
            view! {
                <span class=cn!("w-full truncate text-start", weight)>{node.label.clone()}</span>
                <span class="flex w-full min-w-0 items-center gap-1.5 text-xs">
                    <span class="text-muted-foreground shrink-0 tabular-nums">
                        // Un nombre de quatre chiffres seul n'apprend rien : le nom accessible dit ce qu'il est.
                        <span class="sr-only">"account code "</span>
                        {code}
                    </span>
                    <span aria-hidden="true" class="bg-border h-2.5 w-px shrink-0"></span>
                    <span class="truncate tabular-nums">{node.description.clone()}</span>
                </span>
            }
            .into_any(),
        )
    });
    let trigger_class = Signal::derive(move || {
        cn!("w-full justify-between gap-2 font-normal", if value.with(String::is_empty) { "" } else { "pe-8" })
    });
    view! {
        <div class="flex w-full justify-center p-4">
            <Cascader
                items=accounts()
                value=value
                on_value_change=move |next| value.set(next)
                selectable=CascaderSelectable::Any
                indicator=false
                render_label=render_label
            >
                <div class="relative w-80">
                    <CascaderTrigger
                        attr:aria-label="Expense account"
                        show_icon=Signal::derive(move || value.with(String::is_empty))
                        render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class(trigger_class)
                    >
                        {move || selected_account().map(|account| account_tile(account, IconTileSize::Xs, ""))}
                        // Le bouton n'a pas la hauteur de la tuile des lignes : le choix s'affiche sans icône.
                        <CascaderValue show_icon=false placeholder="Assign an expense account" class="min-w-0 flex-1" />
                    </CascaderTrigger>
                    <Show when=move || !value.with(String::is_empty)>
                        <Button
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::IconXs
                            attr:aria-label="Clear account"
                            on:click=move |_| value.set(String::new())
                            class="absolute end-1 top-1/2 -translate-y-1/2"
                        >
                            <Icon icon=lucide::XICON />
                        </Button>
                    </Show>
                </div>
                <CascaderContent class="w-80">
                    <CascaderPanel>
                        <CascaderNav>
                            <CascaderInput placeholder="Search accounts..." />
                        </CascaderNav>
                        <CascaderBreadcrumb />
                        <CascaderEmpty />
                        <CascaderList>
                            <CascaderItems />
                        </CascaderList>
                        <CascaderStatus />
                    </CascaderPanel>
                </CascaderContent>
            </Cascader>
        </div>
    }
}
