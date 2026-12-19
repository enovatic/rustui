use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;
use std::sync::Arc;

fn reset_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::ROTATE_CCW_ICON class="size-4" /> })
}

// Les lignes arrivent à plat, comme d'une table : chacune nomme son parent.
struct ParentId(Option<&'static str>);

fn row(value: &str, label: &str, parent_id: Option<&'static str>) -> CascaderNode {
    CascaderNode::new(value, label).data(ParentId(parent_id))
}

fn rows() -> Vec<CascaderNode> {
    vec![
        row("3", "Marketing", Some("1")),
        row("1", "North America", None),
        row("5", "Sales", Some("2")),
        row("2", "Europe", None),
        row("4", "Engineering", Some("1")),
        row("7", "Platform", Some("4")),
        row("6", "Support", Some("2")),
        row("8", "Product", Some("4")),
        row("9", "Design", Some("2")),
        row("11", "Field Sales", Some("10")),
        row("10", "Latin America", None),
        row("13", "Partnerships", Some("12")),
        row("12", "Asia Pacific", None),
        row("15", "Operations", Some("14")),
        row("14", "Middle East", None),
        row("16", "Africa", None),
        row("17", "Distribution", Some("16")),
        row("18", "Oceania", None),
        row("19", "Retail", Some("18")),
        row("20", "Infrastructure", Some("7")),
        row("21", "Developer Tools", Some("7")),
        row("22", "Customer Success", Some("12")),
    ]
}

#[component]
fn ResetAction() -> impl IntoView {
    let selection = use_cascader_selection();
    view! {
        <CascaderAction
            icon=reset_icon()
            disabled=Signal::derive(move || selection.is_empty())
            on_select=move |()| selection.clear()
        >
            "Reset selection"
        </CascaderAction>
    }
}

#[component]
pub fn CCascader8() -> impl IntoView {
    let value = RwSignal::new(String::new());
    let get_parent: CascaderGetParent =
        Arc::new(|node| node.data_as::<ParentId>().and_then(|parent| parent.0).map(str::to_string));
    view! {
        <div class="flex w-full flex-col items-center gap-3 p-4">
            <Cascader items=rows() get_parent=get_parent value=value on_value_change=move |next| value.set(next)>
                <CascaderTrigger
                    attr:aria-label="Department"
                    render=button_as(ButtonVariant::Outline, ButtonSize::Default)
                        .with_class("w-72 justify-between gap-2 font-normal")
                >
                    <CascaderValue placeholder="Select a department" />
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
