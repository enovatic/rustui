use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

fn users_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::USERS_ICON class="size-4" /> })
}

fn text_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::TYPE_ICON class="size-4" /> })
}

fn mail_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::MAIL_ICON class="size-4" /> })
}

fn phone_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::PHONE_ICON class="size-4" /> })
}

fn tag_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::TAG_ICON class="size-4" /> })
}

fn money_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::BANKNOTE_ICON class="size-4" /> })
}

fn calendar_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::CALENDAR_ICON class="size-4" /> })
}

fn house_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::HOUSE_ICON class="size-4" /> })
}

fn building_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::BUILDING_ICON class="size-4" /> })
}

fn hash_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::HASH_ICON class="size-4" /> })
}

fn pin_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::MAP_PIN_ICON class="size-4" /> })
}

fn globe_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::GLOBE_ICON class="size-4" /> })
}

fn target_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::TARGET_ICON class="size-4" /> })
}

fn cart_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::SHOPPING_CART_ICON class="size-4" /> })
}

fn status_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::CIRCLE_DASHED_ICON class="size-4" /> })
}

fn store_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::STORE_ICON class="size-4" /> })
}

fn list_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::LIST_ICON class="size-4" /> })
}

fn card_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::CREDIT_CARD_ICON class="size-4" /> })
}

fn wallet_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::WALLET_ICON class="size-4" /> })
}

fn calendar_done_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::CALENDAR_CHECK_ICON class="size-4" /> })
}

fn package_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::PACKAGE_ICON class="size-4" /> })
}

fn code_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::QR_CODE_ICON class="size-4" /> })
}

fn archive_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::ARCHIVE_ICON class="size-4" /> })
}

fn receipt_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::RECEIPT_ICON class="size-4" /> })
}

fn calendar_due_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::CALENDAR_CLOCK_ICON class="size-4" /> })
}

fn truck_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::TRUCK_ICON class="size-4" /> })
}

fn route_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::ROUTE_ICON class="size-4" /> })
}

fn undo_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::ROTATE_CCW_ICON class="size-4" /> })
}

fn approved_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::USER_CHECK_ICON class="size-4" /> })
}

fn repeat_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::REPEAT_ICON class="size-4" /> })
}

fn layers_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::LAYERS_ICON class="size-4" /> })
}

fn monitor_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::MONITOR_ICON class="size-4" /> })
}

fn browser_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::APP_WINDOW_ICON class="size-4" /> })
}

fn wifi_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::WIFI_ICON class="size-4" /> })
}

fn timer_icon() -> ViewFn {
    ViewFn::from(|| view! { <Icon icon=lucide::TIMER_ICON class="size-4" /> })
}

fn fields() -> Vec<CascaderNode> {
    vec![
        CascaderNode::new("customers", "Customers").icon(users_icon()).children([
            CascaderNode::new("customers.name", "Name").icon(text_icon()),
            CascaderNode::new("customers.email", "Email").icon(mail_icon()),
            CascaderNode::new("customers.phone", "Phone").icon(phone_icon()),
            CascaderNode::new("customers.segment", "Segment").icon(tag_icon()),
            CascaderNode::new("customers.lifetime_value", "Lifetime value").icon(money_icon()),
            CascaderNode::new("customers.signed_up", "Signed up").icon(calendar_icon()),
            CascaderNode::new("customers.address", "Address").icon(house_icon()).children([
                CascaderNode::new("customers.address.street", "Street").icon(text_icon()),
                CascaderNode::new("customers.address.city", "City").icon(building_icon()),
                CascaderNode::new("customers.address.postal_code", "Postal code").icon(hash_icon()),
                CascaderNode::new("customers.address.region", "Region").icon(pin_icon()),
                CascaderNode::new("customers.address.country", "Country").icon(globe_icon()),
                CascaderNode::new("customers.address.coordinates", "Coordinates").icon(target_icon()),
            ]),
        ]),
        CascaderNode::new("orders", "Orders").icon(cart_icon()).children([
            CascaderNode::new("orders.number", "Order number").icon(hash_icon()),
            CascaderNode::new("orders.total", "Total").icon(money_icon()),
            CascaderNode::new("orders.status", "Status").icon(status_icon()),
            CascaderNode::new("orders.channel", "Channel").icon(store_icon()),
            CascaderNode::new("orders.line_items", "Line items").icon(list_icon()),
            CascaderNode::new("orders.placed_at", "Placed at").icon(calendar_icon()),
            CascaderNode::new("orders.payment", "Payment").icon(card_icon()).children([
                CascaderNode::new("orders.payment.method", "Method").icon(wallet_icon()),
                CascaderNode::new("orders.payment.card_brand", "Card brand").icon(card_icon()),
                CascaderNode::new("orders.payment.last_four", "Last four").icon(hash_icon()),
                CascaderNode::new("orders.payment.authorized_at", "Authorized at").icon(calendar_icon()),
                CascaderNode::new("orders.payment.captured_at", "Captured at").icon(calendar_done_icon()),
                CascaderNode::new("orders.payment.processor_fee", "Processor fee").icon(money_icon()),
            ]),
        ]),
        CascaderNode::new("products", "Products").icon(package_icon()).children([
            CascaderNode::new("products.name", "Name").icon(text_icon()),
            CascaderNode::new("products.sku", "SKU").icon(code_icon()),
            CascaderNode::new("products.price", "Price").icon(money_icon()),
            CascaderNode::new("products.stock", "Stock on hand").icon(archive_icon()),
            CascaderNode::new("products.category", "Category").icon(tag_icon()),
            CascaderNode::new("products.created_at", "Created at").icon(calendar_icon()),
        ]),
        CascaderNode::new("invoices", "Invoices").icon(receipt_icon()).children([
            CascaderNode::new("invoices.number", "Number").icon(hash_icon()),
            CascaderNode::new("invoices.amount_due", "Amount due").icon(money_icon()),
            CascaderNode::new("invoices.status", "Status").icon(status_icon()),
            CascaderNode::new("invoices.issued_at", "Issued at").icon(calendar_icon()),
            CascaderNode::new("invoices.due_date", "Due date").icon(calendar_due_icon()),
            CascaderNode::new("invoices.paid_at", "Paid at").icon(calendar_done_icon()),
        ]),
        CascaderNode::new("shipments", "Shipments").icon(truck_icon()).children([
            CascaderNode::new("shipments.carrier", "Carrier").icon(truck_icon()),
            CascaderNode::new("shipments.tracking", "Tracking number").icon(route_icon()),
            CascaderNode::new("shipments.destination", "Destination").icon(pin_icon()),
            CascaderNode::new("shipments.status", "Status").icon(status_icon()),
            CascaderNode::new("shipments.shipped_at", "Shipped at").icon(calendar_icon()),
            CascaderNode::new("shipments.delivered_at", "Delivered at").icon(calendar_done_icon()),
        ]),
        CascaderNode::new("refunds", "Refunds").icon(undo_icon()).children([
            CascaderNode::new("refunds.amount", "Amount").icon(money_icon()),
            CascaderNode::new("refunds.reason", "Reason").icon(text_icon()),
            CascaderNode::new("refunds.status", "Status").icon(status_icon()),
            CascaderNode::new("refunds.approved_by", "Approved by").icon(approved_icon()),
            CascaderNode::new("refunds.requested_at", "Requested at").icon(calendar_icon()),
            CascaderNode::new("refunds.processed_at", "Processed at").icon(calendar_done_icon()),
        ]),
        CascaderNode::new("subscriptions", "Subscriptions").icon(repeat_icon()).children([
            CascaderNode::new("subscriptions.plan", "Plan").icon(layers_icon()),
            CascaderNode::new("subscriptions.seats", "Seats").icon(users_icon()),
            CascaderNode::new("subscriptions.mrr", "Monthly revenue").icon(money_icon()),
            CascaderNode::new("subscriptions.status", "Status").icon(status_icon()),
            CascaderNode::new("subscriptions.started_at", "Started at").icon(calendar_icon()),
            CascaderNode::new("subscriptions.renews_at", "Renews at").icon(calendar_due_icon()),
        ]),
        CascaderNode::new("sessions", "Sessions").icon(monitor_icon()).children([
            CascaderNode::new("sessions.device", "Device").icon(monitor_icon()),
            CascaderNode::new("sessions.browser", "Browser").icon(browser_icon()),
            CascaderNode::new("sessions.ip_address", "IP address").icon(wifi_icon()),
            CascaderNode::new("sessions.location", "Location").icon(pin_icon()),
            CascaderNode::new("sessions.started_at", "Started at").icon(calendar_icon()),
            CascaderNode::new("sessions.duration", "Duration").icon(timer_icon()),
        ]),
    ]
}

// Lues dans les chemins et non dans les choix : un chemin porte ses ancêtres et sa feuille.
#[component]
fn ColumnChips() -> impl IntoView {
    let selection = use_cascader_selection();
    move || {
        if selection.is_empty() {
            return view! { <p class="text-muted-foreground text-sm">"No columns yet. Pick a table to start."</p> }
                .into_any();
        }
        let chips = selection
            .paths()
            .into_iter()
            .filter_map(|path| {
                let node = path.last()?.clone();
                let label = path.iter().map(|ancestor| ancestor.label.as_str()).collect::<Vec<_>>().join(" / ");
                let name = format!("Remove {label}");
                Some(view! {
                    <Badge variant=BadgeVariant::Secondary class="gap-0.5">
                        {label}
                        <Button
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Icon
                            attr:aria-label=name
                            on:click=move |_| selection.remove(&node.value)
                            class="size-3 hover:bg-transparent"
                        >
                            <Icon icon=lucide::XICON />
                        </Button>
                    </Badge>
                })
            })
            .collect_view();
        view! { <div class="flex flex-wrap items-center gap-1.5">{chips}</div> }.into_any()
    }
}

#[component]
pub fn CCascader17() -> impl IntoView {
    let value = RwSignal::new(Vec::<String>::new());
    view! {
        <div class="flex w-full items-start justify-center self-start px-4 pt-6 pb-4">
            <div class="flex w-full max-w-md flex-col gap-3">
                <Cascader multiple=true items=fields() values=value on_values_change=move |next| value.set(next)>
                    <CascaderTrigger
                        attr:aria-label="Report columns"
                        render=button_as(ButtonVariant::Outline, ButtonSize::Default)
                            .with_class("w-full justify-between gap-2 font-normal")
                    >
                        <CascaderValue placeholder="Add a column..." display=CascaderValueDisplay::Count />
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
                    <ColumnChips />
                </Cascader>
            </div>
        </div>
    }
}
