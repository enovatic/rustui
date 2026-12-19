use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

fn icon(icon: rustui::icons::IconData) -> ViewFn {
    ViewFn::from(move || view! { <Icon icon=icon class="size-4" /> })
}

fn node(value: &str, label: &str, glyph: rustui::icons::IconData) -> CascaderNode {
    CascaderNode::new(value, label).icon(icon(glyph))
}

fn attributes() -> Vec<CascaderNode> {
    vec![
        node("record-id", "Record ID", lucide::HASH_ICON),
        node("person", "Person", lucide::USERS_ICON).count(24).children([
            node("person.name", "Name", lucide::TYPE_ICON),
            node("person.email", "Email addresses", lucide::AT_SIGN_ICON).keywords(["mail"]),
            node("person.title", "Job title", lucide::TYPE_ICON),
            node("person.company", "Company", lucide::USERS_ICON).count(8).children([
                node("person.company.name", "Company name", lucide::TYPE_ICON),
                node("person.company.domain", "Domain", lucide::TYPE_ICON),
                node("person.company.employees", "Employees", lucide::HASH_ICON),
            ]),
        ]),
        node("email", "Primary email address", lucide::AT_SIGN_ICON).keywords(["mail"]),
        node("user-id", "User ID", lucide::TYPE_ICON),
        node("workspaces", "Workspaces", lucide::USERS_ICON).count(9).children([
            node("workspaces.name", "Name", lucide::TYPE_ICON),
            node("workspaces.plan", "Plan", lucide::TYPE_ICON),
            node("workspaces.seats", "Seats", lucide::HASH_ICON),
        ]),
        node("next-task", "Next due task", lucide::SQUARE_CHECK_ICON).count(1).children([node(
            "next-task.due",
            "Due date",
            lucide::CALENDAR_CLOCK_ICON,
        )]),
        node("created-at", "Created at", lucide::CALENDAR_CLOCK_ICON),
        node("created-by", "Created by", lucide::USER_ICON),
    ]
}

#[component]
pub fn CCascader1() -> impl IntoView {
    let value = RwSignal::new(String::new());
    view! {
        <div class="flex w-full justify-center p-4">
            <Cascader items=attributes() value=value on_value_change=move |next| value.set(next)>
                <CascaderTrigger
                    attr:aria-label="Attribute"
                    render=button_as(ButtonVariant::Outline, ButtonSize::Default)
                        .with_class("w-72 justify-between gap-2 font-normal")
                >
                    <CascaderValue placeholder="Select an attribute" max_segments=3 />
                </CascaderTrigger>
                <CascaderContent class="w-80">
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
        </div>
    }
}
