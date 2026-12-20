use leptos::prelude::*;
use rustui::*;
use std::collections::HashMap;

fn menu() -> Vec<CascaderNode> {
    vec![
        CascaderNode::new("food", "Food").children([
            CascaderNode::new("food.mains", "Mains").children([
                CascaderNode::new("food.mains.pasta", "Pasta"),
                CascaderNode::new("food.mains.curry", "Curry"),
                CascaderNode::new("food.mains.risotto", "Risotto"),
            ]),
            CascaderNode::new("food.sides", "Sides"),
            CascaderNode::new("food.salads", "Salads"),
        ]),
        CascaderNode::new("drinks", "Drinks").children([
            CascaderNode::new("drinks.coffee", "Coffee"),
            CascaderNode::new("drinks.tea", "Tea"),
            CascaderNode::new("drinks.juice", "Juice"),
        ]),
        CascaderNode::new("breakfast", "Breakfast")
            .children([CascaderNode::new("breakfast.pastry", "Pastries"), CascaderNode::new("breakfast.eggs", "Eggs")]),
        CascaderNode::new("desserts", "Desserts").children([
            CascaderNode::new("desserts.cake", "Cake"),
            CascaderNode::new("desserts.icecream", "Ice cream"),
        ]),
        CascaderNode::new("snacks", "Snacks")
            .children([CascaderNode::new("snacks.crisps", "Crisps"), CascaderNode::new("snacks.nuts", "Nuts")]),
        CascaderNode::new("specials", "Specials").children([
            CascaderNode::new("specials.soup", "Soup of the day"),
            CascaderNode::new("specials.roast", "Sunday roast"),
        ]),
        CascaderNode::new("kids", "Kids menu")
            .children([CascaderNode::new("kids.pasta", "Pasta"), CascaderNode::new("kids.fruit", "Fruit plate")]),
        CascaderNode::new("water", "Still water"),
    ]
}

fn labels(nodes: &[CascaderNode], into: &mut HashMap<String, String>) {
    for node in nodes {
        into.insert(node.value.clone(), node.label.clone());
        labels(&node.children, into);
    }
}

#[component]
pub fn CCascader9() -> impl IntoView {
    let all = StoredValue::new({
        let mut all = HashMap::new();
        labels(&menu(), &mut all);
        all
    });
    let value = RwSignal::new(String::new());
    let path = RwSignal::new(Vec::<String>::new());
    let query = RwSignal::new(String::new());
    let open = RwSignal::new(false);
    let last_change = RwSignal::new("(none yet)".to_string());
    let go_to = move |next: Vec<String>| {
        path.set(next);
        query.set(String::new());
        open.set(true);
    };
    let here = move || {
        let path = path.get();
        if path.is_empty() {
            return "root".to_string();
        }
        all.with_value(|all| {
            path.iter()
                .map(|entry| all.get(entry).cloned().unwrap_or_else(|| entry.clone()))
                .collect::<Vec<_>>()
                .join(" / ")
        })
    };
    let on_change = move |change: CascaderChange| {
        let trail = change.path.iter().map(|node| node.label.as_str()).collect::<Vec<_>>().join(" / ");
        last_change.set(format!("{}: {trail}", change.reason.as_str()));
    };
    view! {
        <div class="flex w-full flex-col items-center gap-3 p-4">
            <Cascader
                items=menu()
                value=value
                on_value_change=move |next| value.set(next)
                on_change=on_change
                path=path
                on_path_change=move |next| path.set(next)
                input_value=query
                on_input_value_change=move |next| query.set(next)
                open=open
                on_open_change=move |next| open.set(next)
                reveal_selected=false
            >
                <CascaderTrigger
                    attr:aria-label="Menu item"
                    render=button_as(ButtonVariant::Outline, ButtonSize::Default)
                        .with_class("w-72 justify-between gap-2 font-normal")
                >
                    <CascaderValue placeholder="Pick an item" />
                </CascaderTrigger>
                <CascaderContent class="w-72">
                    <CascaderPanel>
                        <CascaderNav>
                            <CascaderInput />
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
            <div class="flex flex-wrap items-center justify-center gap-2">
                <Button
                    size=ButtonSize::Sm
                    variant=ButtonVariant::Outline
                    on:click=move |_| go_to(vec!["food".to_string(), "food.mains".to_string()])
                >
                    "Jump to Mains"
                </Button>
                <Button size=ButtonSize::Sm variant=ButtonVariant::Outline on:click=move |_| go_to(Vec::new())>
                    "Reset to root"
                </Button>
                <Button
                    size=ButtonSize::Sm
                    variant=ButtonVariant::Outline
                    disabled=Signal::derive(move || value.get().is_empty())
                    on:click=move |_| {
                        value.set(String::new());
                        last_change.set("cleared from outside".to_string());
                    }
                >
                    "Clear selection"
                </Button>
            </div>
            <dl class="text-muted-foreground grid w-72 grid-cols-[3.5rem_1fr] gap-x-3 gap-y-1 font-mono text-xs">
                <dt>"path"</dt>
                <dd class="text-foreground truncate">{here}</dd>
                <dt>"query"</dt>
                <dd class="text-foreground truncate">
                    {move || { let q = query.get(); if q.is_empty() { "(empty)".to_string() } else { q } }}
                </dd>
                <dt>"open"</dt>
                <dd class="text-foreground">{move || if open.get() { "true" } else { "false" }}</dd>
                <dt>"change"</dt>
                <dd class="text-foreground truncate">{move || last_change.get()}</dd>
            </dl>
        </div>
    }
}
