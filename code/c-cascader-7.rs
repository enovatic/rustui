use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

fn getting_started_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::ROCKET_ICON class="size-4" /> })
}

fn install_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::DOWNLOAD_ICON class="size-4" /> })
}

fn theming_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::SLIDERS_HORIZONTAL_ICON class="size-4" /> })
}

fn cli_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::TERMINAL_ICON class="size-4" /> })
}

fn upgrade_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::REFRESH_CW_ICON class="size-4" /> })
}

fn components_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::LAYOUT_GRID_ICON class="size-4" /> })
}

fn cascader_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::CHEVRONS_RIGHT_ICON class="size-4" /> })
}

fn data_grid_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::TABLE_ICON class="size-4" /> })
}

fn kanban_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::KANBAN_ICON class="size-4" /> })
}

fn gantt_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::CHART_BAR_ICON class="size-4" /> })
}

fn calendar_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::CALENDAR_DAYS_ICON class="size-4" /> })
}

fn primitives_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::LAYERS_ICON class="size-4" /> })
}

fn frame_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::APP_WINDOW_ICON class="size-4" /> })
}

fn badge_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::BADGE_CHECK_ICON class="size-4" /> })
}

fn stepper_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::ROUTE_ICON class="size-4" /> })
}

fn guides_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::BOOK_OPEN_ICON class="size-4" /> })
}

fn forms_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::CLIPBOARD_LIST_ICON class="size-4" /> })
}

fn accessibility_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::CIRCLE_USER_ROUND_ICON class="size-4" /> })
}

fn dark_mode_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::MOON_ICON class="size-4" /> })
}

fn styles_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::PALETTE_ICON class="size-4" /> })
}

fn nova_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::SPARKLES_ICON class="size-4" /> })
}

fn lyra_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::MUSIC_ICON class="size-4" /> })
}

fn maia_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::STAR_ICON class="size-4" /> })
}

fn sera_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::SUN_ICON class="size-4" /> })
}

fn integrations_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::PUZZLE_ICON class="size-4" /> })
}

fn next_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::GLOBE_ICON class="size-4" /> })
}

fn vite_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::ZAP_ICON class="size-4" /> })
}

fn remix_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::GIT_MERGE_ICON class="size-4" /> })
}

fn mcp_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::BOT_ICON class="size-4" /> })
}

fn setup_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::SETTINGS_ICON class="size-4" /> })
}

fn tools_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::WRENCH_ICON class="size-4" /> })
}

fn changelog_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::TAG_ICON class="size-4" /> })
}

fn docs() -> Vec<CascaderNode> {
    vec![
        CascaderNode::new("getting-started", "Getting started").icon(getting_started_icon()).children([
            CascaderNode::new("gs.install", "Installation").icon(install_icon()),
            CascaderNode::new("gs.theming", "Theming").icon(theming_icon()),
            CascaderNode::new("gs.cli", "CLI").icon(cli_icon()),
            CascaderNode::new("gs.upgrade", "Upgrading").icon(upgrade_icon()),
        ]),
        CascaderNode::new("components", "Components").icon(components_icon()).children([
            CascaderNode::new("c.cascader", "Cascader").icon(cascader_icon()),
            CascaderNode::new("c.data-grid", "Data Grid").icon(data_grid_icon()),
            CascaderNode::new("c.kanban", "Kanban").icon(kanban_icon()),
            CascaderNode::new("c.gantt", "Gantt").icon(gantt_icon()),
            CascaderNode::new("c.calendar", "Event Calendar").icon(calendar_icon()),
        ]),
        CascaderNode::new("primitives", "Primitives").icon(primitives_icon()).children([
            CascaderNode::new("p.frame", "Frame").icon(frame_icon()),
            CascaderNode::new("p.badge", "Badge").icon(badge_icon()),
            CascaderNode::new("p.stepper", "Stepper").icon(stepper_icon()),
        ]),
        CascaderNode::new("guides", "Guides").icon(guides_icon()).children([
            CascaderNode::new("g.forms", "Forms").icon(forms_icon()),
            CascaderNode::new("g.a11y", "Accessibility").icon(accessibility_icon()),
            CascaderNode::new("g.dark-mode", "Dark mode").icon(dark_mode_icon()),
        ]),
        CascaderNode::new("styles", "Styles").icon(styles_icon()).children([
            CascaderNode::new("s.nova", "Nova").icon(nova_icon()),
            CascaderNode::new("s.lyra", "Lyra").icon(lyra_icon()),
            CascaderNode::new("s.maia", "Maia").icon(maia_icon()),
            CascaderNode::new("s.sera", "Sera").icon(sera_icon()),
        ]),
        CascaderNode::new("integrations", "Integrations").icon(integrations_icon()).children([
            CascaderNode::new("i.next", "Next.js").icon(next_icon()),
            CascaderNode::new("i.vite", "Vite").icon(vite_icon()),
            CascaderNode::new("i.remix", "Remix").icon(remix_icon()),
        ]),
        CascaderNode::new("mcp", "MCP").icon(mcp_icon()).children([
            CascaderNode::new("m.setup", "Setup").icon(setup_icon()),
            CascaderNode::new("m.tools", "Tools").icon(tools_icon()),
        ]),
        CascaderNode::new("changelog", "Changelog").icon(changelog_icon()),
    ]
}

#[component]
pub fn CCascader7() -> impl IntoView {
    let value = RwSignal::new(String::new());
    view! {
        <div class="flex w-full items-start justify-center self-start px-4 pt-6 pb-4">
            <div class="flex w-full max-w-md flex-col gap-3">
                <Cascader inline=true items=docs() value=value on_value_change=move |next| value.set(next)>
                    <Card class="py-0">
                        <CascaderPanel>
                            <CascaderNav>
                                <CascaderInput placeholder="Search documentation..." />
                            </CascaderNav>
                            <CascaderBreadcrumb />
                            <CascaderEmpty />
                            // Sans surface, rien d'autre ne borne la hauteur du panneau.
                            <CascaderList max_height="240px">
                                <CascaderItems />
                            </CascaderList>
                            <CascaderStatus />
                        </CascaderPanel>
                    </Card>
                </Cascader>
            </div>
        </div>
    }
}
