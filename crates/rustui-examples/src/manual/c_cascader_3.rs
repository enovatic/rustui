use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

fn folder_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::FOLDER_ICON /> })
}

fn file_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::FILE_TEXT_ICON /> })
}

fn tree() -> Vec<CascaderNode> {
    vec![
        CascaderNode::new("app", "app").icon(folder_icon()).children([
            CascaderNode::new("app/dashboard", "dashboard").icon(folder_icon()).children([
                CascaderNode::new("app/dashboard/page.tsx", "page.tsx").icon(file_icon()),
                CascaderNode::new("app/dashboard/layout.tsx", "layout.tsx").icon(file_icon()),
            ]),
            CascaderNode::new("app/settings", "settings").icon(folder_icon()).children([
                CascaderNode::new("app/settings/page.tsx", "page.tsx").icon(file_icon()),
                CascaderNode::new("app/settings/billing.tsx", "billing.tsx").icon(file_icon()),
            ]),
            CascaderNode::new("app/layout.tsx", "layout.tsx").icon(file_icon()),
        ]),
        CascaderNode::new("components", "components").icon(folder_icon()).children([
            CascaderNode::new("components/button.tsx", "button.tsx").icon(file_icon()),
            CascaderNode::new("components/page-header.tsx", "page-header.tsx").icon(file_icon()),
            CascaderNode::new("components/data-table.tsx", "data-table.tsx").icon(file_icon()),
        ]),
        CascaderNode::new("hooks", "hooks").icon(folder_icon()).children([
            CascaderNode::new("hooks/use-user.ts", "use-user.ts").icon(file_icon()),
            CascaderNode::new("hooks/use-toast.ts", "use-toast.ts").icon(file_icon()),
        ]),
        CascaderNode::new("lib", "lib").icon(folder_icon()).children([
            CascaderNode::new("lib/utils.ts", "utils.ts").icon(file_icon()),
            CascaderNode::new("lib/auth.ts", "auth.ts").icon(file_icon()),
            CascaderNode::new("lib/db.ts", "db.ts").icon(file_icon()),
        ]),
        CascaderNode::new("server", "server").icon(folder_icon()).children([
            CascaderNode::new("server/actions", "actions").icon(folder_icon()).children([
                CascaderNode::new("server/actions/billing.ts", "billing.ts").icon(file_icon()),
                CascaderNode::new("server/actions/invite.ts", "invite.ts").icon(file_icon()),
            ]),
            CascaderNode::new("server/client.ts", "client.ts").icon(file_icon()),
        ]),
        CascaderNode::new("styles", "styles").icon(folder_icon()).children([
            CascaderNode::new("styles/globals.css", "globals.css").icon(file_icon()),
            CascaderNode::new("styles/theme.css", "theme.css").icon(file_icon()),
        ]),
        CascaderNode::new("tests", "tests").icon(folder_icon()).children([
            CascaderNode::new("tests/auth.test.ts", "auth.test.ts").icon(file_icon()),
            CascaderNode::new("tests/billing.test.ts", "billing.test.ts").icon(file_icon()),
        ]),
        CascaderNode::new("scripts", "scripts").icon(folder_icon()).children([
            CascaderNode::new("scripts/seed.ts", "seed.ts").icon(file_icon()),
            CascaderNode::new("scripts/build.ts", "build.ts").icon(file_icon()),
        ]),
    ]
}

#[component]
pub fn CCascader3() -> impl IntoView {
    let value = RwSignal::new(String::new());
    view! {
        <div class="flex w-full flex-col items-center gap-3 p-4">
            <Cascader
                items=tree()
                value=value
                on_value_change=move |next| value.set(next)
                search_scope=CascaderSearchScope::Deep
            >
                <CascaderTrigger
                    attr:aria-label="File"
                    render=button_as(ButtonVariant::Outline, ButtonSize::Default)
                        .with_class("w-72 justify-between gap-2 font-normal")
                >
                    <CascaderValue placeholder="Find a file" max_segments=3 />
                </CascaderTrigger>
                <CascaderContent class="w-80">
                    <CascaderPanel>
                        <CascaderNav>
                            <CascaderInput placeholder="Search all files..." />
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
