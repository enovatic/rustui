use leptos::prelude::*;
use rustui::*;

use leptos::web_sys::{FormData, SubmitEvent};

fn topics() -> Vec<CascaderNode> {
    vec![
        CascaderNode::new("billing", "Billing").children([
            CascaderNode::new("billing.invoice", "Invoice question"),
            CascaderNode::new("billing.refund", "Refund request"),
            CascaderNode::new("billing.plan", "Change plan"),
            CascaderNode::new("billing.tax", "Tax details"),
        ]),
        CascaderNode::new("technical", "Technical").children([
            CascaderNode::new("technical.api", "API").children([
                CascaderNode::new("technical.api.auth", "Authentication"),
                CascaderNode::new("technical.api.limits", "Rate limits"),
                CascaderNode::new("technical.api.webhooks", "Webhooks"),
            ]),
            CascaderNode::new("technical.bug", "Bug report"),
            CascaderNode::new("technical.performance", "Performance"),
        ]),
        CascaderNode::new("account", "Account").children([
            CascaderNode::new("account.login", "Cannot sign in"),
            CascaderNode::new("account.email", "Change email"),
            CascaderNode::new("account.delete", "Delete account"),
        ]),
        CascaderNode::new("team", "Team").children([
            CascaderNode::new("team.invite", "Invites"),
            CascaderNode::new("team.seats", "Seats"),
            CascaderNode::new("team.roles", "Roles"),
        ]),
        CascaderNode::new("licensing", "Licensing").children([
            CascaderNode::new("licensing.key", "License key"),
            CascaderNode::new("licensing.transfer", "Transfer a license"),
        ]),
        CascaderNode::new("security", "Security").children([
            CascaderNode::new("security.report", "Report a vulnerability"),
            CascaderNode::new("security.sso", "SSO setup"),
        ]),
        CascaderNode::new("feedback", "Product feedback"),
        CascaderNode::new("other", "Something else"),
    ]
}

#[component]
pub fn CCascader12() -> impl IntoView {
    let submitted = RwSignal::new(None::<String>);
    let on_submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        let form = event_target(&ev);
        let Ok(data) = FormData::new_with_form(&form) else { return };
        submitted.set(Some(data.get("topic").as_string().unwrap_or_default()));
    };
    view! {
        <div class="flex w-full justify-center p-4">
            <form class="flex w-full max-w-sm flex-col gap-4" on:submit=on_submit>
                <Field>
                    <FieldLabel html_for="topic-trigger">"What do you need help with?"</FieldLabel>
                    <Cascader items=topics() name="topic">
                        <CascaderTrigger
                            id="topic-trigger"
                            render=button_as(ButtonVariant::Outline, ButtonSize::Default)
                                .with_class("w-full justify-between gap-2 font-normal")
                        >
                            <CascaderValue placeholder="Select a topic" />
                        </CascaderTrigger>
                        <CascaderContent class="w-(--anchor-width)">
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
                    <FieldDescription>"Pick the most specific topic you can."</FieldDescription>
                </Field>
                <Button r#type="submit" class="w-full">
                    "Submit request"
                </Button>
                {move || submitted.get().map(|topic| view! {
                    <p class="text-muted-foreground text-xs">
                        "Submitted " <code class="text-foreground">"topic=" {topic}</code>
                    </p>
                })}
            </form>
        </div>
    }
}
