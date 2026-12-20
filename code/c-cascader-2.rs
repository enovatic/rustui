use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

fn billing_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::CREDIT_CARD_ICON class="size-4" /> })
}

fn view_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::EYE_ICON class="size-4" /> })
}

fn subscription_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::REPEAT_ICON class="size-4" /> })
}

fn refund_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::BANKNOTE_ICON class="size-4" /> })
}

fn edit_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::PENCIL_ICON class="size-4" /> })
}

fn members_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::USERS_ICON class="size-4" /> })
}

fn invite_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::USER_PLUS_ICON class="size-4" /> })
}

fn remove_member_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::USER_MINUS_ICON class="size-4" /> })
}

fn role_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::USER_ROUND_COG_ICON class="size-4" /> })
}

fn projects_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::FOLDER_ICON class="size-4" /> })
}

fn transfer_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::ARROW_LEFT_RIGHT_ICON class="size-4" /> })
}

fn delete_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::TRASH2_ICON class="size-4" /> })
}

fn deployments_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::ROCKET_ICON class="size-4" /> })
}

fn promote_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::CLOUD_UPLOAD_ICON class="size-4" /> })
}

fn rollback_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::ROTATE_CCW_ICON class="size-4" /> })
}

fn domains_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::GLOBE_ICON class="size-4" /> })
}

fn attach_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::LINK_ICON class="size-4" /> })
}

fn certificate_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::SHIELD_CHECK_ICON class="size-4" /> })
}

fn secrets_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::KEY_ICON class="size-4" /> })
}

fn rotate_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::REFRESH_CW_ICON class="size-4" /> })
}

fn audit_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::CLIPBOARD_LIST_ICON class="size-4" /> })
}

fn export_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::DOWNLOAD_ICON class="size-4" /> })
}

fn support_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::LIFE_BUOY_ICON class="size-4" /> })
}

fn reply_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::CORNER_UP_LEFT_ICON class="size-4" /> })
}

fn permissions() -> Vec<CascaderNode> {
    vec![
        CascaderNode::new("billing", "Billing").icon(billing_icon()).children([
            CascaderNode::new("billing.read", "View invoices").icon(view_icon()),
            CascaderNode::new("billing.write", "Manage subscription").icon(subscription_icon()),
            CascaderNode::new("billing.refund", "Issue refunds").icon(refund_icon()),
            CascaderNode::new("billing.tax", "Edit tax details").icon(edit_icon()),
        ]),
        CascaderNode::new("members", "Members").icon(members_icon()).children([
            CascaderNode::new("members.read", "View members").icon(view_icon()),
            CascaderNode::new("members.invite", "Invite members").icon(invite_icon()),
            CascaderNode::new("members.remove", "Remove members").icon(remove_member_icon()),
            CascaderNode::new("members.roles", "Assign roles").icon(role_icon()),
        ]),
        CascaderNode::new("projects", "Projects").icon(projects_icon()).children([
            CascaderNode::new("projects.read", "View projects").icon(view_icon()),
            CascaderNode::new("projects.write", "Edit projects").icon(edit_icon()),
            CascaderNode::new("projects.transfer", "Transfer projects").icon(transfer_icon()),
            CascaderNode::new("projects.delete", "Delete projects").icon(delete_icon()).disabled(true),
        ]),
        CascaderNode::new("deployments", "Deployments").icon(deployments_icon()).children([
            CascaderNode::new("deployments.read", "View deployments").icon(view_icon()),
            CascaderNode::new("deployments.ship", "Promote to production").icon(promote_icon()),
            CascaderNode::new("deployments.rollback", "Roll back").icon(rollback_icon()),
        ]),
        CascaderNode::new("domains", "Domains").icon(domains_icon()).children([
            CascaderNode::new("domains.read", "View domains").icon(view_icon()),
            CascaderNode::new("domains.attach", "Attach a domain").icon(attach_icon()),
            CascaderNode::new("domains.certs", "Manage certificates").icon(certificate_icon()),
        ]),
        CascaderNode::new("secrets", "Secrets").icon(secrets_icon()).children([
            CascaderNode::new("secrets.read", "Read secrets").icon(view_icon()),
            CascaderNode::new("secrets.write", "Rotate secrets").icon(rotate_icon()),
        ]),
        CascaderNode::new("audit", "Audit log").icon(audit_icon()).children([
            CascaderNode::new("audit.read", "Read the audit log").icon(view_icon()),
            CascaderNode::new("audit.export", "Export the audit log").icon(export_icon()),
        ]),
        CascaderNode::new("support", "Support").icon(support_icon()).children([
            CascaderNode::new("support.read", "View tickets").icon(view_icon()),
            CascaderNode::new("support.reply", "Reply to tickets").icon(reply_icon()),
        ]),
    ]
}

// Le cercle barré dit « effacer », comme le bouton du champ : une seule commande, offerte deux fois.
fn clear_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::CIRCLE_XICON class="size-4" /> })
}

#[component]
fn ClearAction() -> impl IntoView {
    let selection = use_cascader_selection();
    view! {
        <CascaderAction
            icon=clear_icon()
            disabled=Signal::derive(move || selection.is_empty())
            on_select=move |()| selection.clear()
        >
            "Clear selection"
        </CascaderAction>
    }
}

#[component]
pub fn CCascader2() -> impl IntoView {
    let value = RwSignal::new(Vec::<String>::new());
    let has_selection = move || value.with(|value| !value.is_empty());
    // `transition-colors` et non `transition-all` : la marge `pe-8` ne doit pas glisser quand on efface.
    let trigger_class = Signal::derive(move || {
        cn!("w-full justify-between gap-2 font-normal transition-colors", if has_selection() { "pe-8" } else { "" })
    });
    view! {
        <div class="flex w-full justify-center p-4">
            <Cascader multiple=true max=5usize items=permissions() values=value on_values_change=move |next| value.set(next)>
                <div class="relative w-72">
                    <CascaderTrigger
                        attr:aria-label="Permissions"
                        show_icon=Signal::derive(move || !has_selection())
                        render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class(trigger_class)
                    >
                        <CascaderValue placeholder="Select permissions" />
                    </CascaderTrigger>
                    <Show when=has_selection>
                        <Button
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::IconXs
                            attr:aria-label="Clear all permissions"
                            on:click=move |_| value.set(Vec::new())
                            class="absolute end-1 top-1/2 -translate-y-1/2 transition-none"
                        >
                            <Icon icon=lucide::XICON />
                        </Button>
                    </Show>
                </div>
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
                        <CascaderFooter>
                            <ClearAction />
                        </CascaderFooter>
                        <CascaderStatus />
                    </CascaderPanel>
                </CascaderContent>
            </Cascader>
        </div>
    }
}
