use leptos::prelude::*;
use rustui::icons::{IconData, lucide};
use rustui::*;
use std::time::Duration;

const PINNED: [&str; 3] = ["Checkout API", "Design system", "Status page"];

/// Name, open issues and icon.
const PROJECTS: [(&str, u32, IconData); 8] = [
    ("Checkout API", 8, lucide::PACKAGE_ICON),
    ("Design system", 3, lucide::PALETTE_ICON),
    ("Edge cache", 2, lucide::GLOBE_ICON),
    ("Growth experiments", 11, lucide::BAR_CHART3_ICON),
    ("Marketing site", 4, lucide::FILE_TEXT_ICON),
    ("Mobile client", 6, lucide::SMARTPHONE_ICON),
    ("Payments ledger", 1, lucide::DATABASE_ICON),
    ("Search index", 5, lucide::TERMINAL_ICON),
];

/// Label, time and whether it failed.
const RUNS: [(&str, &str, bool); 4] = [
    ("Nightly contract tests", "08:12", false),
    ("Payment webhook replay", "07:40", true),
    ("Index rebuild", "06:55", false),
    ("Locale export", "06:02", false),
];

/// Out of the filter's reach on purpose: a query that matches nothing still leaves a usable panel.
#[component]
fn PinnedProjects() -> impl IntoView {
    view! {
        <SidebarGroup>
            <SidebarGroupLabel>"Pinned"</SidebarGroupLabel>
            <SidebarGroupContent>
                <SidebarMenu>
                    {PINNED
                        .map(|name| {
                            view! {
                                <SidebarMenuItem>
                                    <SidebarMenuButton render=As::a().attr("href", "#")>
                                        <Icon icon=lucide::BOOKMARK_ICON />
                                        <span>{name}</span>
                                    </SidebarMenuButton>
                                </SidebarMenuItem>
                            }
                        })
                        .collect_view()}
                </SidebarMenu>
            </SidebarGroupContent>
        </SidebarGroup>
    }
}

#[component]
fn RunRow(label: &'static str, time: &'static str, failed: bool) -> impl IntoView {
    let (icon, tone, outcome) = if failed {
        (lucide::ALERT_CIRCLE_ICON, "text-destructive size-3.5 shrink-0", "Failed")
    } else {
        (lucide::CIRCLE_CHECK_ICON, "text-success size-3.5 shrink-0", "Succeeded")
    };
    view! {
        <div class="flex items-center gap-2 text-sm">
            <Icon icon=icon class=tone />
            <span class="sr-only">{outcome}</span>
            <span class="min-w-0 flex-1 truncate">{label}</span>
            <span class="text-muted-foreground shrink-0 text-xs tabular-nums">{time}</span>
        </div>
    }
}

#[component]
fn ProjectFilter(query: RwSignal<String>) -> impl IntoView {
    let clear = move || {
        view! {
            <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                <InputGroupButton
                    size=InputGroupButtonSize::IconXs
                    attr:aria-label="Clear filter"
                    on:click=move |_| query.set(String::new())
                >
                    <Icon icon=lucide::XICON />
                </InputGroupButton>
            </InputGroupAddon>
        }
    };
    let typed = Memo::new(move |_| !query.read().is_empty());
    view! {
        // A form, so that Enter in the field does not submit the page.
        <form on:submit=move |ev| ev.prevent_default()>
            <SidebarGroup class="py-0">
                <SidebarGroupContent>
                    <InputGroup>
                        <InputGroupAddon>
                            <Icon icon=lucide::SEARCH_ICON />
                        </InputGroupAddon>
                        <InputGroupInput
                            attr:placeholder="Filter projects"
                            attr:aria-label="Filter projects"
                            attr:value=move || query.get()
                            prop:value=move || query.get()
                            on:input=move |ev| query.set(event_target_value(&ev))
                        />
                        {move || typed.get().then(clear)}
                    </InputGroup>
                </SidebarGroupContent>
            </SidebarGroup>
        </form>
    }
}

/// Loaded, loading or empty.
#[component]
fn ProjectList(
    query: RwSignal<String>,
    #[prop(into)] loading: Signal<bool>,
    on_refresh: Callback<()>,
) -> impl IntoView {
    let found = move || {
        let needle = query.read().trim().to_lowercase();
        PROJECTS.into_iter().filter(move |(name, ..)| name.to_lowercase().contains(&needle))
    };
    let turning = move || if loading.get() { "size-4 animate-spin" } else { "size-4" };
    let skeletons =
        || (0..6).map(|_| view! { <SidebarMenuItem><SidebarMenuSkeleton show_icon=true /></SidebarMenuItem> });
    let projects = move || {
        view! {
            <For
                each=found
                key=|(name, ..)| *name
                children=|(name, open, icon)| {
                    view! {
                        <SidebarMenuItem>
                            <SidebarMenuButton render=As::a().attr("href", "#")>
                                <Icon icon=icon />
                                <span>{name}</span>
                            </SidebarMenuButton>
                            <SidebarMenuBadge>{open}</SidebarMenuBadge>
                        </SidebarMenuItem>
                    }
                }
            />
        }
    };
    view! {
        <SidebarGroup>
            <SidebarGroupLabel>"All projects"</SidebarGroupLabel>
            <SidebarGroupAction attr:r#type="button" on:click=move |_| on_refresh.run(())>
                <Icon icon=lucide::LOADER_CIRCLE_ICON class=Signal::derive(move || turning().to_string()) />
                <span class="sr-only">"Refresh projects"</span>
            </SidebarGroupAction>
            <SidebarGroupContent>
                <SidebarMenu attr:aria-busy=move || loading.get().to_string()>
                    {move || {
                        if loading.get() { skeletons().collect_view().into_any() } else { projects().into_any() }
                    }}
                </SidebarMenu>
                // Outside the menu: a paragraph is not allowed in a list.
                {move || {
                    (!loading.get() && found().next().is_none())
                        .then(|| {
                            view! {
                                <p class="text-sidebar-foreground/70 px-2 py-6 text-center text-xs">
                                    "No projects match" " " <span class="text-sidebar-foreground">{query.get()}</span> "."
                                </p>
                            }
                        })
                }}
            </SidebarGroupContent>
        </SidebarGroup>
    }
}

#[component]
fn ProjectOverview() -> impl IntoView {
    view! {
        <SidebarInset class="min-w-0 overflow-hidden">
            <header class="flex h-12 shrink-0 items-center gap-2 border-b px-4">
                <SidebarTrigger class="-ms-1" />
                <h2 class="truncate text-sm font-medium">"Checkout API"</h2>
                <span class="text-muted-foreground ml-auto shrink-0 text-xs">"Updated 4m ago"</span>
            </header>
            <div class="min-w-0 flex-1 overflow-auto p-4">
                <Card size=CardSize::Sm>
                    <CardHeader>
                        <CardTitle>"Recent runs"</CardTitle>
                    </CardHeader>
                    <CardContent>
                        <div class="flex flex-col gap-2.5">
                            {RUNS
                                .map(|(label, time, failed)| view! { <RunRow label=label time=time failed=failed /> })
                                .collect_view()}
                        </div>
                    </CardContent>
                </Card>
            </div>
        </SidebarInset>
    }
}

#[component]
pub fn CSidebar5() -> impl IntoView {
    let query = RwSignal::new(String::new());
    let loading = RwSignal::new(false);
    let timer = StoredValue::new(None::<TimeoutHandle>);
    let stop = move || {
        if let Some(timer) = timer.try_update_value(Option::take).flatten() {
            timer.clear();
        }
    };
    on_cleanup(stop);
    let refresh = Callback::new(move |()| {
        stop();
        loading.set(true);
        timer.set_value(set_timeout_with_handle(move || loading.set(false), Duration::from_millis(900)).ok());
    });
    view! {
        <SidebarProvider class="relative h-dvh min-h-0 w-full overflow-hidden">
            <Sidebar class="absolute h-full">
                <SidebarHeader>
                    <ProjectFilter query=query />
                </SidebarHeader>
                <SidebarContent attr:role="navigation" attr:aria-label="Projects">
                    <PinnedProjects />
                    <SidebarSeparator class="mx-0" />
                    <ProjectList query=query loading=loading on_refresh=refresh />
                </SidebarContent>
                <SidebarFooter>
                    <SidebarSeparator class="mx-0" />
                    <p class="text-sidebar-foreground/70 px-2 text-xs">"Free plan, 8 of 10 projects"</p>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm class="w-full">
                        "Upgrade plan"
                    </Button>
                </SidebarFooter>
            </Sidebar>
            <ProjectOverview />
        </SidebarProvider>
    }
}
