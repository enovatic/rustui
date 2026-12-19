//! Pendants des cas de `tools/parity/fixtures`, pour des usages qu'aucun exemple d'origine ne couvre.
use leptos::prelude::*;
use rustui::date::{TimeZone, Wall};
use rustui::*;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

type Case = (&'static str, fn() -> AnyView);

pub static FIXTURES: &[Case] = &[
    ("x-navigation-menu-1", navigation_menu_1),
    ("x-navigation-menu-2", navigation_menu_2),
    ("x-drawer-1", drawer_1),
    ("x-drawer-2", drawer_2),
    ("x-drawer-3", drawer_3),
    ("x-cascader-1", cascader_1),
    ("x-cascader-2", || cascader_cascade(CascaderCheckedStrategy::Parent, false)),
    ("x-cascader-3", || cascader_cascade(CascaderCheckedStrategy::Child, true)),
    ("x-cascader-4", cascader_4),
    ("x-cascader-5", cascader_5),
    ("x-tree-1", || movable_tree(true)),
    ("x-tree-2", || movable_tree(false)),
    ("x-gantt-1", gantt_1),
    ("x-filters-1", filters_1),
];

fn navigation_menu_1() -> AnyView {
    let link = || As::a().attr("href", "#");
    view! {
        <div class="flex items-center justify-center">
            <Button>"Before"</Button>
            <NavigationMenu>
                <NavigationMenuList>
                    <NavigationMenuItem>
                        <NavigationMenuTrigger>"Getting started"</NavigationMenuTrigger>
                        <NavigationMenuContent>
                            <ul class="w-80">
                                <li><NavigationMenuLink render=link()>"Introduction"</NavigationMenuLink></li>
                                <li>
                                    <NavigationMenuLink render=link() active=true close_on_click=true>"Installation"</NavigationMenuLink>
                                </li>
                            </ul>
                        </NavigationMenuContent>
                    </NavigationMenuItem>
                    <NavigationMenuItem>
                        <NavigationMenuTrigger>"Components"</NavigationMenuTrigger>
                        <NavigationMenuContent>
                            <div class="w-[500px]">
                                <ul class="grid grid-cols-2 gap-1">
                                    <li><NavigationMenuLink render=link()>"Dialog"</NavigationMenuLink></li>
                                    <li><NavigationMenuLink render=link()>"Popover"</NavigationMenuLink></li>
                                    <li><NavigationMenuLink render=link()>"Select"</NavigationMenuLink></li>
                                    <li><NavigationMenuLink render=link()>"Tooltip"</NavigationMenuLink></li>
                                </ul>
                                <Button class="w-full">"Learn more"</Button>
                            </div>
                        </NavigationMenuContent>
                    </NavigationMenuItem>
                    <NavigationMenuItem>
                        <NavigationMenuLink render=link() class=navigation_menu_trigger_style()>"Documentation"</NavigationMenuLink>
                    </NavigationMenuItem>
                    <NavigationMenuItem value="status">
                        <NavigationMenuTrigger>"Status"</NavigationMenuTrigger>
                        <NavigationMenuContent>
                            <ul class="grid w-[200px] gap-2">
                                <li><NavigationMenuLink render=link()>"Backlog"</NavigationMenuLink></li>
                            </ul>
                        </NavigationMenuContent>
                        <NavigationMenuIndicator />
                    </NavigationMenuItem>
                </NavigationMenuList>
            </NavigationMenu>
            <Button>"After"</Button>
        </div>
    }
    .into_any()
}

fn navigation_menu_2() -> AnyView {
    let link = || As::a().attr("href", "#");
    view! {
        <div class="flex items-center justify-center">
            <NavigationMenu orientation=Orientation::Vertical default_value="two" align=Align::Center>
                <NavigationMenuList class="flex-col">
                    <NavigationMenuItem value="one">
                        <NavigationMenuTrigger>"Getting started"</NavigationMenuTrigger>
                        <NavigationMenuContent>
                            <ul class="w-80">
                                <li><NavigationMenuLink render=link()>"Introduction"</NavigationMenuLink></li>
                            </ul>
                        </NavigationMenuContent>
                    </NavigationMenuItem>
                    <NavigationMenuItem value="two">
                        <NavigationMenuTrigger>"Status"</NavigationMenuTrigger>
                        <NavigationMenuContent>
                            <ul class="grid w-[200px] gap-2">
                                <li><NavigationMenuLink render=link()>"Backlog"</NavigationMenuLink></li>
                                <li><NavigationMenuLink render=link()>"Done"</NavigationMenuLink></li>
                            </ul>
                        </NavigationMenuContent>
                    </NavigationMenuItem>
                    <NavigationMenuItem value="three">
                        <NavigationMenuTrigger disabled=true>"Components"</NavigationMenuTrigger>
                    </NavigationMenuItem>
                </NavigationMenuList>
            </NavigationMenu>
        </div>
    }
    .into_any()
}

fn drawer_1() -> AnyView {
    let drawer = |sequential: bool| {
        let points = vec!["148px".into(), 0.5.into(), 1.0.into()];
        view! {
            <Drawer show_swipe_handle=true snap_points=points snap_to_sequential_points=sequential>
                <DrawerTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>"Open"</DrawerTrigger>
                <DrawerContent>
                    <DrawerHeader>
                        <DrawerTitle>"Invoices"</DrawerTitle>
                        <DrawerDescription>"Three invoices are waiting."</DrawerDescription>
                    </DrawerHeader>
                    <DrawerFooter>
                        <DrawerClose render=button_as(ButtonVariant::Default, ButtonSize::Default)>"Done"</DrawerClose>
                    </DrawerFooter>
                </DrawerContent>
            </Drawer>
        }
    };
    view! { <div class="flex items-center justify-center gap-2">{drawer(false)} {drawer(true)}</div> }.into_any()
}

fn drawer_2() -> AnyView {
    view! {
        <div class="flex items-center justify-center gap-2">
            <Drawer show_swipe_handle=true>
                <DrawerTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>"Account"</DrawerTrigger>
                <DrawerContent>
                    <DrawerHeader>
                        <DrawerTitle>"Account"</DrawerTitle>
                        <DrawerDescription>"Sign-in and billing."</DrawerDescription>
                    </DrawerHeader>
                    <div class="h-60 p-4">
                        <Drawer show_swipe_handle=true>
                            <DrawerTrigger render=button_as(ButtonVariant::Default, ButtonSize::Default)>"Billing"</DrawerTrigger>
                            <DrawerContent>
                                <DrawerHeader>
                                    <DrawerTitle>"Billing"</DrawerTitle>
                                    <DrawerDescription>"Paid by card."</DrawerDescription>
                                </DrawerHeader>
                                <div class="h-40 p-4"><Button>"Change card"</Button></div>
                            </DrawerContent>
                        </Drawer>
                    </div>
                </DrawerContent>
            </Drawer>
            <Drawer show_swipe_handle=true modal=false swipe_direction=SwipeDirection::Right>
                <DrawerTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>"Filters"</DrawerTrigger>
                <DrawerContent>
                    <DrawerHeader>
                        <DrawerTitle>"Filters"</DrawerTitle>
                        <DrawerDescription>"Two filters are active."</DrawerDescription>
                    </DrawerHeader>
                </DrawerContent>
            </Drawer>
        </div>
    }
    .into_any()
}

fn drawer_3() -> AnyView {
    let open = RwSignal::new(false);
    let points = vec![0.3.into(), 1.0.into()];
    view! {
        <div class="flex items-center justify-center gap-2">
            <Drawer
                show_swipe_handle=true
                swipe_direction=SwipeDirection::Up
                open=open
                on_open_change=move |next| if next { open.set(true) }
                snap_points=points
                default_snap_point=1.0
                disable_pointer_dismissal=true
            >
                <DrawerTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>"Open"</DrawerTrigger>
                <DrawerContent>
                    <DrawerHeader>
                        <DrawerTitle>"Locked"</DrawerTitle>
                        <DrawerDescription>"Nothing closes this one."</DrawerDescription>
                    </DrawerHeader>
                </DrawerContent>
            </Drawer>
        </div>
    }
    .into_any()
}

fn cascader_nodes() -> Vec<CascaderNode> {
    vec![
        CascaderNode::new("name", "Name"),
        CascaderNode::new("address", "Address")
            .children([CascaderNode::new("address.city", "City"), CascaderNode::new("address.country", "Country")]),
        CascaderNode::new("billing", "Billing")
            .children([CascaderNode::new("billing.zip", "Postcode"), CascaderNode::new("billing.country", "Country")]),
    ]
}

fn cascader_1() -> AnyView {
    let anchor = use_cascader_anchor();
    view! {
        <div class="mx-auto w-full max-w-sm p-4">
            <Cascader
                items=cascader_nodes()
                multiple=true
                default_values=["address.country", "name", "billing.country", "billing.zip"]
            >
                <CascaderChips anchor=anchor placeholder="Select attributes" />
                <CascaderContent anchor=anchor>
                    <CascaderPanel>
                        <CascaderNav>
                            <CascaderBreadcrumb />
                            <CascaderInput />
                        </CascaderNav>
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
    .into_any()
}

const CITIES: [(&str, [&str; 2]); 3] =
    [("north", ["Lille", "Roubaix"]), ("south", ["Nice", "Cannes"]), ("west", ["Brest", "Vannes"])];

fn capitalized(text: &str) -> String {
    format!("{}{}", text[..1].to_uppercase(), &text[1..])
}

fn region(value: &str) -> CascaderNode {
    CascaderNode::new(value, capitalized(value)).has_children(true)
}

fn city(parent: &str, name: &str) -> CascaderNode {
    CascaderNode::new(format!("{parent}.{}", name.to_lowercase()), name)
}

async fn pause() {
    let (done, finished) = futures::channel::oneshot::channel();
    set_timeout(
        move || {
            let _ = done.send(());
        },
        Duration::from_millis(120),
    );
    let _ = finished.await;
}

fn cascader_4() -> AnyView {
    let log = RwSignal::new(Vec::<String>::new());
    let source = RwSignal::new("a".to_string());
    let broken = RwSignal::new(true);
    let say = move |line: String| log.update(|log| log.push(line));
    let get_children: CascaderGetChildren = Arc::new(move |node, context| {
        say(format!("{} {}", context.reason.as_str(), node.as_ref().map_or("-", |node| node.value.as_str())));
        Box::pin(async move {
            pause().await;
            let Some(node) = node else {
                return Ok(CITIES.iter().map(|(name, _)| region(name)).collect::<Vec<_>>().into());
            };
            let (parent, names) = CITIES.iter().find(|(name, _)| *name == node.value).expect("region connue");
            Ok(names.iter().map(|name| city(parent, name)).collect::<Vec<_>>().into())
        })
    });
    let on_search: CascaderOnSearch = Arc::new(move |query, context| {
        say(format!("search {query} [{}]", context.path.join(",")));
        Box::pin(async move {
            pause().await;
            if query == "br" && broken.get_untracked() {
                broken.set(false);
                return Err("offline".to_string());
            }
            let found = CITIES.iter().flat_map(|(parent, names)| names.iter().map(move |name| (parent, name)));
            let found = found.filter(|(_, name)| name.to_lowercase().contains(&query));
            Ok(found.map(|(parent, name)| city(parent, name)).collect::<Vec<_>>().into())
        })
    });
    let resolve_value: CascaderResolveValue = Arc::new(move |value, _| {
        say(format!("resolve {value}"));
        Box::pin(async move {
            pause().await;
            let (parent, name) = value.split_once('.').expect("ville connue");
            Ok(vec![region(parent), city(parent, &capitalized(name))])
        })
    });
    let on_load_error = move |error: CascaderLoadError| {
        say(format!("{} {} {}", error.message, error.parent.as_deref().unwrap_or("null"), error.reason.as_str()))
    };
    view! {
        <div class="mx-auto flex w-full max-w-sm flex-col gap-3 p-4">
            <Cascader
                items=Vec::new()
                load_key=source
                prefetch=true
                search_debounce=200.0
                default_value="south.nice"
                name="city"
                form="profile"
                get_children=get_children
                on_search=on_search
                resolve_value=resolve_value
                on_load_error=on_load_error
            >
                <CascaderTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                    <CascaderValue display=CascaderValueDisplay::Path placeholder="City" />
                </CascaderTrigger>
                <CascaderContent>
                    <CascaderPanel>
                        <CascaderNav>
                            <CascaderBreadcrumb />
                            <CascaderInput />
                        </CascaderNav>
                        <CascaderEmpty />
                        <CascaderList>
                            <CascaderItems />
                        </CascaderList>
                        <CascaderStatus />
                    </CascaderPanel>
                </CascaderContent>
            </Cascader>
            <Button variant=ButtonVariant::Secondary on:click=move |_| source.update(|source| source.push('a'))>
                "Change source"
            </Button>
            <pre>{move || log.read().join("\n")}</pre>
        </div>
    }
    .into_any()
}

fn cascader_5() -> AnyView {
    let items = vec![
        CascaderNode::new("address", "Address").children([
            CascaderNode::new("address.city", "City").children([CascaderNode::new("address.city.zip", "Zip")]),
            CascaderNode::new("address.country", "Country"),
        ]),
        CascaderNode::new("billing", "Billing").children([CascaderNode::new("billing.zip", "Postcode")]),
        CascaderNode::new("closed", "Closed").disabled(true).children([CascaderNode::new("closed.a", "A")]),
        CascaderNode::new("name", "Name"),
    ];
    view! {
        <div class="w-full max-w-2xl p-4">
            <Cascader
                items=items
                inline=true
                mode=CascaderMode::Columns
                expand_trigger=CascaderExpandTrigger::Hover
                default_input_value="s"
            >
                <CascaderPanel>
                    <CascaderNav>
                        <CascaderBreadcrumb />
                        <CascaderInput />
                    </CascaderNav>
                    <CascaderColumns />
                    <CascaderStatus />
                </CascaderPanel>
            </Cascader>
        </div>
    }
    .into_any()
}

fn cascader_cascade(strategy: CascaderCheckedStrategy, invalid: bool) -> AnyView {
    let anchor = use_cascader_anchor();
    view! {
        <div class="mx-auto w-full max-w-sm p-4">
            <Cascader
                items=cascader_nodes()
                multiple=true
                cascade=true
                invalid=invalid
                mode=CascaderMode::Tree
                selectable=CascaderSelectable::Any
                default_expanded=vec!["address".to_string(), "billing".to_string()]
                default_values=["address", "address.city", "address.country", "billing.zip"]
            >
                <CascaderChips anchor=anchor placeholder="Select attributes" strategy=strategy />
                <CascaderContent anchor=anchor>
                    <CascaderPanel>
                        <CascaderNav>
                            <CascaderInput show_back=false />
                        </CascaderNav>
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
    .into_any()
}

/// Nom d'un élément, d'après son identifiant.
fn tree_name(id: &str) -> &'static str {
    match id {
        "sales" => "Sales",
        "leads" => "Leads",
        "accounts" => "Accounts",
        "acme" => "Acme",
        "globex" => "Globex",
        "support" => "Support",
        "open" => "Open tickets",
        "closed" => "Closed tickets",
        "archive" => "Archive",
        "notes" => "Notes",
        _ => "Root",
    }
}

/// `full` : on choisit aussi une place entre deux éléments, et on sélectionne.
fn movable_tree(full: bool) -> AnyView {
    let own = |ids: &[&str]| ids.iter().map(ToString::to_string).collect::<Vec<_>>();
    let children = RwSignal::new(HashMap::from([
        ("root".to_string(), own(&["sales", "support", "archive", "notes"])),
        ("sales".to_string(), own(&["leads", "accounts"])),
        ("accounts".to_string(), own(&["acme", "globex"])),
        ("support".to_string(), own(&["open", "closed"])),
        ("archive".to_string(), vec![]),
    ]));
    let drag = TreeDrag::changing_children(move |id, next| children.update(|children| _ = children.insert(id, next)));
    let options = TreeOptions::new(
        "root",
        |id| id.to_string(),
        |id| tree_name(id).to_string(),
        move |id: &String| children.with(|children| children.get(id).cloned().unwrap_or_default()),
    );
    let tree = use_tree(TreeOptions {
        is_item_folder: std::sync::Arc::new(move |id| children.with(|children| children.contains_key(id))),
        expanded_items: own(&["sales", "accounts"]),
        selectable: full,
        drag: Some(if full { drag } else { drag.only_into_items() }),
        ..options
    });
    view! {
        <div class="mx-auto w-80 p-4">
            <Tree tree=tree>
                <For each=move || tree.items() key=|item| item.id() let:item>
                    <TreeItem item=item>
                        <TreeItemLabel />
                    </TreeItem>
                </For>
                <TreeDragLine />
            </Tree>
        </div>
    }
    .into_any()
}

fn december(day: u32, hour: i64) -> Moment {
    TimeZone::LOCAL.moment(Wall::new(Date::new(2026, 12, day).expect("jour valide"), hour, 0))
}

#[component]
fn GanttBarText() -> impl IntoView {
    let bar = use_gantt_bar();
    let title = move || bar.segment.with(|one| one.occurrence.event.title.to_uppercase());
    view! { <span class="truncate">{title} {move || if bar.is_selected.get() { " *" } else { "" }}</span> }
}

#[component]
fn GanttBars() -> impl IntoView {
    let gantt = use_gantt();
    let range = MomentRange::new(december(13, 0), december(20, 0));
    let bars = move || {
        let mut bars = untrack(|| gantt.occurrences());
        bars.sort_by(|a, b| a.event.id.cmp(&b.event.id));
        let segment = |index: usize| Signal::stored(GanttSegment::new(bars[index].clone(), range));
        let link = As::a().attr("href", "#review");
        view! {
            <GanttBar segment=segment(0) class="h-8" />
            <GanttBar segment=segment(1) class="h-8" />
            <GanttBar segment=segment(2) class="h-8" />
            <GanttBar segment=segment(3) class="h-8" />
            <GanttBar segment=segment(0) label_outside=true row_title="Plan" />
            <GanttBar segment=segment(3) class="h-8">
                <GanttBarText />
            </GanttBar>
            <GanttBar segment=segment(1) render=link class="h-8" />
        }
    };
    view! { <div class="flex w-80 flex-col gap-2 p-4">{bars}</div> }
}

fn gantt_1() -> AnyView {
    let bar = |id: &str, title: &str, from: Moment, to: Moment, row: &str| ScheduleEvent {
        resource_id: Some(row.to_string()),
        ..ScheduleEvent::new(id, title, from, to)
    };
    let events = vec![
        ScheduleEvent {
            all_day: true,
            progress: Some(40.0),
            color: Some("var(--color-blue-500)".to_string()),
            ..bar("a", "Brief", december(14, 0), december(17, 0), "plan")
        },
        bar("b", "Review", december(16, 9), december(16, 11), "plan"),
        bar("c", "Launch", december(18, 0), december(18, 0), "ship"),
        ScheduleEvent {
            all_day: true,
            progress: Some(100.0),
            color: Some("var(--color-rose-500)".to_string()),
            ..bar("d", "Build", december(1, 0), december(30, 0), "ship")
        },
    ];
    let rows = vec![GanttResource::new("plan", "Planning"), GanttResource::new("ship", "Shipping")];
    let interactions = ScheduleInteractions { drag: true, resize: true, select_slot: false };
    view! {
        <Gantt
            events=events
            resources=rows
            default_date=december(16, 0)
            default_scale=GanttScale::Week
            interactions=interactions
        >
            <GanttBars />
        </Gantt>
    }
    .into_any()
}

#[component]
fn FilterRows() -> impl IntoView {
    let filters = use_filters();
    let ids = Memo::new(move |_| filters.query().flat_rules().iter().map(|rule| rule.id.clone()).collect::<Vec<_>>());
    let rule = move |id: String| {
        let kept = Memo::new(move |before: Option<&FilterRule>| {
            let query = filters.query();
            query.find_rule(&id).or(before).expect("regle posee").clone()
        });
        Signal::derive(move || kept.get())
    };
    let place = move |id: String| {
        Signal::derive(move || {
            let query = filters.query();
            let index = ids.read().iter().position(|other| *other == id).unwrap_or_default();
            FilterRowPosition { index, parent_id: query.id, combinator: query.combinator, depth: 1 }
        })
    };
    let surfaces = move |id: String| {
        let rule = rule(id);
        let label = move || match rule.with(|rule| rule.path[0].clone()).as_str() {
            "title" => "Title",
            "status" => "Status",
            _ => "Points",
        };
        let operator = move || rule.with(|rule| rule.operator.clone());
        let value = move || match rule.with(|rule| rule.value.to_string()) {
            value if value.is_empty() => "Value".to_string(),
            value => value,
        };
        let trigger = FilterTrigger::new(|| button_as(ButtonVariant::Ghost, ButtonSize::Default), value);
        view! {
            <div class="flex items-center gap-2">
                <span>{label}</span>
                <FilterOperatorPopover
                    rule=rule
                    class="min-w-60"
                    render=button_as(ButtonVariant::Secondary, ButtonSize::Default)
                >
                    {operator}
                </FilterOperatorPopover>
                <FilterValuePopover rule=rule class="p-2" trigger=trigger />
            </div>
        }
    };
    view! {
        <div class="flex w-full flex-col gap-3">
            <For each=move || ids.get() key=|id| id.clone() let(id)>
                <FilterAdvancedRow rule=rule(id.clone()) position=place(id) />
            </For>
            <For each=move || ids.get() key=|id| id.clone() children=surfaces />
        </div>
    }
}

fn filters_1() -> AnyView {
    let options = [("todo", "To do"), ("done", "Done"), ("late", "Late")];
    let fields = vec![
        FilterField::new("title", "Title").value_type(FilterValueType::Text),
        FilterField::new("status", "Status")
            .value_type(FilterValueType::Select)
            .options(options.map(|(value, label)| FilterOption::new(value, label))),
        FilterField::new("points", "Points").value_type(FilterValueType::Number),
    ];
    let query = RwSignal::new(FilterQuery::new([
        FilterRule::new("r1", ["title"], "contains").value("Nova"),
        FilterRule::new("r2", ["status"], "is").value("todo"),
        FilterRule::new("r3", ["points"], "empty"),
    ]));
    view! {
        <div class="w-full max-w-3xl p-4">
            <Filters
                fields=fields
                query=query
                on_query_change=move |change: FilterChange| query.set(change.query)
                reorderable=true
            >
                <FilterRows />
            </Filters>
        </div>
    }
    .into_any()
}
