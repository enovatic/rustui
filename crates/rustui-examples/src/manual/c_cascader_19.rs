use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;
use std::sync::Arc;

struct Marker {
    dot: &'static str,
    hint: Option<&'static str>,
}

fn marker(dot: &'static str) -> Marker {
    Marker { dot, hint: None }
}

fn hinted(dot: &'static str, hint: &'static str) -> Marker {
    Marker { dot, hint: Some(hint) }
}

fn workflow() -> Vec<CascaderNode> {
    vec![
        CascaderNode::new("status", "Status").children([
            CascaderNode::new("status.backlog", "Backlog").data(marker("bg-slate-400 dark:bg-slate-500")),
            CascaderNode::new("status.todo", "Todo").data(marker("bg-sky-500 dark:bg-sky-400")),
            CascaderNode::new("status.in-progress", "In progress").data(marker("bg-amber-500 dark:bg-amber-400")),
            CascaderNode::new("status.in-review", "In review").data(marker("bg-violet-500 dark:bg-violet-400")),
            CascaderNode::new("status.done", "Done").data(marker("bg-emerald-500 dark:bg-emerald-400")),
            CascaderNode::new("status.cancelled", "Cancelled").data(marker("bg-zinc-400 dark:bg-zinc-500")),
        ]),
        CascaderNode::new("priority", "Priority").children([
            CascaderNode::new("priority.urgent", "Urgent").data(hinted("bg-rose-500 dark:bg-rose-400", "Same day")),
            CascaderNode::new("priority.high", "High").data(hinted("bg-orange-500 dark:bg-orange-400", "This week")),
            CascaderNode::new("priority.medium", "Medium")
                .data(hinted("bg-yellow-500 dark:bg-yellow-400", "This sprint")),
            CascaderNode::new("priority.low", "Low").data(hinted("bg-teal-500 dark:bg-teal-400", "When it fits")),
            CascaderNode::new("priority.none", "No priority").data(marker("bg-slate-400 dark:bg-slate-500")),
        ]),
        CascaderNode::new("type", "Type").children([
            CascaderNode::new("type.feature", "Feature").data(marker("bg-indigo-500 dark:bg-indigo-400")),
            CascaderNode::new("type.bug", "Bug").data(marker("bg-red-500 dark:bg-red-400")),
            CascaderNode::new("type.chore", "Chore").data(marker("bg-stone-400 dark:bg-stone-500")),
            CascaderNode::new("type.docs", "Documentation").data(marker("bg-cyan-500 dark:bg-cyan-400")),
        ]),
        CascaderNode::new("severity", "Severity").children([
            CascaderNode::new("severity.s1", "S1 - outage").data(marker("bg-rose-600 dark:bg-rose-400")),
            CascaderNode::new("severity.s2", "S2 - degraded").data(marker("bg-orange-500 dark:bg-orange-400")),
            CascaderNode::new("severity.s3", "S3 - minor").data(marker("bg-amber-500 dark:bg-amber-400")),
            CascaderNode::new("severity.s4", "S4 - cosmetic").data(marker("bg-lime-500 dark:bg-lime-400")),
        ]),
        CascaderNode::new("effort", "Effort").children([
            CascaderNode::new("effort.xs", "XS").data(marker("bg-emerald-500 dark:bg-emerald-400")),
            CascaderNode::new("effort.s", "S").data(marker("bg-teal-500 dark:bg-teal-400")),
            CascaderNode::new("effort.m", "M").data(marker("bg-sky-500 dark:bg-sky-400")),
            CascaderNode::new("effort.l", "L").data(marker("bg-violet-500 dark:bg-violet-400")),
            CascaderNode::new("effort.xl", "XL").data(marker("bg-fuchsia-500 dark:bg-fuchsia-400")),
        ]),
        CascaderNode::new("stage", "Release stage").children([
            CascaderNode::new("stage.alpha", "Alpha").data(marker("bg-purple-500 dark:bg-purple-400")),
            CascaderNode::new("stage.beta", "Beta").data(marker("bg-blue-500 dark:bg-blue-400")),
            CascaderNode::new("stage.ga", "General availability").data(marker("bg-green-500 dark:bg-green-400")),
        ]),
        CascaderNode::new("risk", "Risk").children([
            CascaderNode::new("risk.blocked", "Blocked").data(marker("bg-red-500 dark:bg-red-400")),
            CascaderNode::new("risk.at-risk", "At risk").data(marker("bg-amber-500 dark:bg-amber-400")),
            CascaderNode::new("risk.on-track", "On track").data(marker("bg-emerald-500 dark:bg-emerald-400")),
        ]),
        CascaderNode::new("confidence", "Confidence").children([
            CascaderNode::new("confidence.high", "High").data(marker("bg-emerald-500 dark:bg-emerald-400")),
            CascaderNode::new("confidence.medium", "Medium").data(marker("bg-yellow-500 dark:bg-yellow-400")),
            CascaderNode::new("confidence.low", "Low").data(marker("bg-rose-500 dark:bg-rose-400")),
        ]),
    ]
}

#[component]
fn WorkflowValue() -> impl IntoView {
    let selection = use_cascader_selection();
    move || {
        let Some(first) = selection.first() else {
            return view! { <span class="text-muted-foreground">"Set a field"</span> }.into_any();
        };
        let group = selection.first_path().into_iter().next().map(|group| group.label);
        let dot = first.data_as::<Marker>().map(|marker| marker.dot).unwrap_or("undefined");
        view! {
            <span class="inline-flex min-w-0 items-center gap-2 leading-4">
                <span aria-hidden="true" class=format!("size-2 shrink-0 rounded-full {dot}")></span>
                <span class="min-w-0 truncate">{first.label.clone()}</span>
                <span class="text-muted-foreground truncate text-xs">{group}</span>
            </span>
        }
        .into_any()
    }
}

#[component]
fn ResetAction() -> impl IntoView {
    let selection = use_cascader_selection();
    view! {
        <CascaderAction
            icon=ViewFn::from(|| view! { <Icon icon=lucide::ROTATE_CCW_ICON class="size-4" /> })
            disabled=Signal::derive(move || selection.is_empty())
            on_select=move |()| selection.clear()
        >
            "Reset selection"
        </CascaderAction>
    }
}

#[component]
pub fn CCascader19() -> impl IntoView {
    let value = RwSignal::new(String::new());
    let render_label: CascaderItemView = Arc::new(|node, state| {
        if state.branch {
            return Some(
                view! { <span class="w-full truncate text-start font-medium">{node.label.clone()}</span> }.into_any(),
            );
        }
        let marker = node.data_as::<Marker>();
        let dot = marker.map(|marker| marker.dot).unwrap_or("undefined");
        let hint = marker.and_then(|marker| marker.hint);
        Some(
            view! {
                <span class="flex w-full min-w-0 items-center gap-2">
                    <span aria-hidden="true" class=format!("size-2 shrink-0 rounded-full {dot}")></span>
                    <span class="min-w-0 flex-1 truncate text-start">{node.label.clone()}</span>
                    {hint.map(|hint| view! { <span class="text-muted-foreground shrink-0 text-xs">{hint}</span> })}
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
            <Cascader items=workflow() value=value on_value_change=move |next| value.set(next) render_label=render_label>
                <div class="relative w-72">
                    <CascaderTrigger
                        attr:aria-label="Workflow field"
                        show_icon=Signal::derive(move || value.with(String::is_empty))
                        render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class(trigger_class)
                    >
                        <WorkflowValue />
                    </CascaderTrigger>
                    <Show when=move || !value.with(String::is_empty)>
                        <Button
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::IconXs
                            attr:aria-label="Reset field"
                            on:click=move |_| value.set(String::new())
                            class="absolute end-1 top-1/2 -translate-y-1/2"
                        >
                            <Icon icon=lucide::XICON />
                        </Button>
                    </Show>
                </div>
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
                        <CascaderFooter>
                            <ResetAction />
                        </CascaderFooter>
                        <CascaderStatus />
                    </CascaderPanel>
                </CascaderContent>
            </Cascader>
        </div>
    }
}
