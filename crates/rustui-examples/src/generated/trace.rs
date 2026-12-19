// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/trace (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CTrace3() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-md flex-col gap-6 text-sm">
            <Message align=MessageAlign::End>
                <MessageContent>
                    <Bubble align=BubbleAlign::End variant=BubbleVariant::Muted>
                        <BubbleContent>"Why did trial signups drop last Tuesday?"</BubbleContent>
                    </Bubble>
                </MessageContent>
            </Message>
            <Message>
                <MessageContent>
                    <div class="flex flex-col gap-4">
                        <Trace>
                            <TraceCollapsible default_open=true>
                                <TraceCollapsibleTrigger>
                                    <TraceLine>
                                        <TraceTitle>"Worked for 38s"</TraceTitle>
                                        <TraceDescription>
                                            "2"
                                            {" queries"}
                                        </TraceDescription>
                                    </TraceLine>
                                </TraceCollapsibleTrigger>
                                <TraceCollapsibleContent keep_mounted=true>
                                    <Trace>
                                        <TraceCollapsible>
                                            <TraceCollapsibleTrigger>
                                                <TraceLine>
                                                    <TraceIcon>
                                                        <Icon icon=lucide::DATABASE_ICON />
                                                    </TraceIcon>
                                                    <TraceTitle>"Queried trial signups by day"</TraceTitle>
                                                    <TraceDescription>"28 rows"</TraceDescription>
                                                </TraceLine>
                                            </TraceCollapsibleTrigger>
                                            <TraceCollapsibleContent>
                                                <CodeBlock code="select date_trunc('day', created_at) as day, count(*)\nfrom trials\nwhere created_at >= current_date - 27\ngroup by 1 order by 1" language="sql" label="Queried trial signups by day" wrap=true />
                                            </TraceCollapsibleContent>
                                        </TraceCollapsible>
                                        <TraceCollapsible>
                                            <TraceCollapsibleTrigger>
                                                <TraceLine>
                                                    <TraceIcon>
                                                        <Icon icon=lucide::DATABASE_ICON />
                                                    </TraceIcon>
                                                    <TraceTitle>"Queried bounces by email domain"</TraceTitle>
                                                    <TraceDescription>"12 rows"</TraceDescription>
                                                </TraceLine>
                                            </TraceCollapsibleTrigger>
                                            <TraceCollapsibleContent>
                                                <CodeBlock code="select split_part(email, '@', 2) as domain, count(*)\nfrom verification_attempts\nwhere status = 'bounced' and created_at::date = '2026-10-06'\ngroup by 1 order by 2 desc limit 12" language="sql" label="Queried bounces by email domain" wrap=true />
                                            </TraceCollapsibleContent>
                                        </TraceCollapsible>
                                    </Trace>
                                </TraceCollapsibleContent>
                            </TraceCollapsible>
                        </Trace>
                        <p class="leading-relaxed text-pretty">
                            "Signups fell 41% because verification emails to Gmail bounced for 4 hours after the DKIM record broke."
                        </p>
                        <Trace>
                            <TraceCollapsible>
                                <TraceCollapsibleTrigger>
                                    <TraceLine>
                                        <TraceIcon>
                                            <Icon icon=lucide::CHART_LINE_ICON />
                                        </TraceIcon>
                                        <TraceTitle>
                                            "Used "
                                            {"2"}
                                            {" dashboards"}
                                        </TraceTitle>
                                    </TraceLine>
                                </TraceCollapsibleTrigger>
                                <TraceCollapsibleContent>
                                    <Trace>
                                        <a href="#">
                                            <TraceLine>
                                                <TraceTitle>"Activation funnel, weekly"</TraceTitle>
                                                <TraceIcon>
                                                    <Icon icon=lucide::CHEVRON_RIGHT_ICON />
                                                </TraceIcon>
                                            </TraceLine>
                                        </a>
                                        <a href="#">
                                            <TraceLine>
                                                <TraceTitle>"Email delivery health"</TraceTitle>
                                                <TraceIcon>
                                                    <Icon icon=lucide::CHEVRON_RIGHT_ICON />
                                                </TraceIcon>
                                            </TraceLine>
                                        </a>
                                    </Trace>
                                </TraceCollapsibleContent>
                            </TraceCollapsible>
                        </Trace>
                    </div>
                </MessageContent>
            </Message>
        </div>
    }
}

#[component]
pub fn CTrace10() -> impl IntoView {
    view! {
        <div class="w-full max-w-md text-sm">
            <Trace>
                <TraceCollapsible default_open=true>
                    <TraceCollapsibleTrigger>
                        <TraceLine>
                            <TraceIcon>
                                <Icon icon=lucide::SERVER_ICON />
                            </TraceIcon>
                            <TraceTitle>
                                <code class="text-xs">"POST /api/checkout"</code>
                            </TraceTitle>
                            <TraceDescription>
                                "842"
                                {" ms"}
                            </TraceDescription>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent keep_mounted=true>
                        <Trace>
                            <TraceCollapsible default_open=false>
                                <TraceCollapsibleTrigger>
                                    <TraceLine>
                                        <TraceIcon>
                                            <Icon icon=lucide::DATABASE_ICON />
                                        </TraceIcon>
                                        <TraceTitle>
                                            <code class="text-xs">"SELECT cart_items"</code>
                                        </TraceTitle>
                                        <TraceDescription>
                                            "96"
                                            {" ms"}
                                        </TraceDescription>
                                    </TraceLine>
                                </TraceCollapsibleTrigger>
                                <TraceCollapsibleContent keep_mounted=true>
                                    <dl class="flex flex-col gap-1 font-mono text-xs">
                                        <div class="flex gap-3">
                                            <dt class="min-w-0 truncate">"db.system.name"</dt>
                                            <dd class="text-foreground ml-auto shrink-0">"postgresql"</dd>
                                        </div>
                                        <div class="flex gap-3">
                                            <dt class="min-w-0 truncate">"db.response.returned_rows"</dt>
                                            <dd class="text-foreground ml-auto shrink-0">"7"</dd>
                                        </div>
                                    </dl>
                                </TraceCollapsibleContent>
                            </TraceCollapsible>
                            <TraceCollapsible default_open=false>
                                <TraceCollapsibleTrigger>
                                    <TraceLine status=TraceLineStatus::Error>
                                        <TraceIcon>
                                            <Icon icon=lucide::GLOBE_ICON />
                                        </TraceIcon>
                                        <TraceTitle>
                                            <code class="text-xs">"POST /inventory/reserve"</code>
                                            " failed"
                                        </TraceTitle>
                                        <TraceDescription>
                                            "34"
                                            {" ms"}
                                        </TraceDescription>
                                    </TraceLine>
                                </TraceCollapsibleTrigger>
                                <TraceCollapsibleContent keep_mounted=true>
                                    <dl class="flex flex-col gap-1 font-mono text-xs">
                                        <div class="flex gap-3">
                                            <dt class="min-w-0 truncate">"http.response.status_code"</dt>
                                            <dd class="text-foreground ml-auto shrink-0">"409"</dd>
                                        </div>
                                        <div class="flex gap-3">
                                            <dt class="min-w-0 truncate">"error.type"</dt>
                                            <dd class="text-foreground ml-auto shrink-0">"409"</dd>
                                        </div>
                                    </dl>
                                </TraceCollapsibleContent>
                            </TraceCollapsible>
                            <TraceCollapsible default_open=false>
                                <TraceCollapsibleTrigger>
                                    <TraceLine>
                                        <TraceIcon>
                                            <Icon icon=lucide::GLOBE_ICON />
                                        </TraceIcon>
                                        <TraceTitle>
                                            <code class="text-xs">"POST /inventory/reserve"</code>
                                        </TraceTitle>
                                        <TraceDescription>
                                            "30"
                                            {" ms"}
                                        </TraceDescription>
                                    </TraceLine>
                                </TraceCollapsibleTrigger>
                                <TraceCollapsibleContent keep_mounted=true>
                                    <dl class="flex flex-col gap-1 font-mono text-xs">
                                        <div class="flex gap-3">
                                            <dt class="min-w-0 truncate">"http.response.status_code"</dt>
                                            <dd class="text-foreground ml-auto shrink-0">"200"</dd>
                                        </div>
                                        <div class="flex gap-3">
                                            <dt class="min-w-0 truncate">"http.request.resend_count"</dt>
                                            <dd class="text-foreground ml-auto shrink-0">"1"</dd>
                                        </div>
                                    </dl>
                                </TraceCollapsibleContent>
                            </TraceCollapsible>
                            <TraceCollapsible default_open=true>
                                <TraceCollapsibleTrigger>
                                    <TraceLine>
                                        <TraceIcon>
                                            <Icon icon=lucide::CODE_ICON />
                                        </TraceIcon>
                                        <TraceTitle>
                                            <code class="text-xs">"payments.createIntent"</code>
                                        </TraceTitle>
                                        <TraceDescription>
                                            "610"
                                            {" ms"}
                                        </TraceDescription>
                                    </TraceLine>
                                </TraceCollapsibleTrigger>
                                <TraceCollapsibleContent keep_mounted=true>
                                    <Trace>
                                        <TraceCollapsible default_open=false>
                                            <TraceCollapsibleTrigger>
                                                <TraceLine>
                                                    <TraceIcon>
                                                        <Icon icon=lucide::GLOBE_ICON />
                                                    </TraceIcon>
                                                    <TraceTitle>
                                                        <code class="text-xs">
                                                            "POST /v1/payment_intents"
                                                        </code>
                                                    </TraceTitle>
                                                    <TraceDescription>
                                                        "598"
                                                        {" ms"}
                                                    </TraceDescription>
                                                    <Badge variant=BadgeVariant::WarningLight>
                                                        "71"
                                                        {"%"}
                                                        <span class="sr-only">" of the request time"</span>
                                                    </Badge>
                                                </TraceLine>
                                            </TraceCollapsibleTrigger>
                                            <TraceCollapsibleContent keep_mounted=true>
                                                <dl class="flex flex-col gap-1 font-mono text-xs">
                                                    <div class="flex gap-3">
                                                        <dt class="min-w-0 truncate">"server.address"</dt>
                                                        <dd class="text-foreground ml-auto shrink-0">
                                                            "api.payments.example"
                                                        </dd>
                                                    </div>
                                                    <div class="flex gap-3">
                                                        <dt class="min-w-0 truncate">
                                                            "http.response.status_code"
                                                        </dt>
                                                        <dd class="text-foreground ml-auto shrink-0">
                                                            "200"
                                                        </dd>
                                                    </div>
                                                </dl>
                                            </TraceCollapsibleContent>
                                        </TraceCollapsible>
                                    </Trace>
                                </TraceCollapsibleContent>
                            </TraceCollapsible>
                        </Trace>
                    </TraceCollapsibleContent>
                </TraceCollapsible>
            </Trace>
        </div>
    }
}

#[component]
pub fn CTrace12() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-lg flex-col gap-4 text-sm">
            <Trace>
                <TraceCollapsible default_open=true>
                    <TraceCollapsibleTrigger>
                        <TraceLine>
                            <TraceTitle>"Hash Join on customer_id"</TraceTitle>
                            <TraceDescription>
                                "798"
                                {" ms"}
                            </TraceDescription>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent keep_mounted=true>
                        <div class="flex flex-col gap-2">
                            <Trace>
                                <TraceCollapsible default_open=true>
                                    <TraceCollapsibleTrigger>
                                        <TraceLine>
                                            <TraceTitle>"Seq Scan on orders"</TraceTitle>
                                            <TraceDescription>
                                                "642"
                                                {" ms"}
                                            </TraceDescription>
                                            <Badge variant=BadgeVariant::WarningLight>
                                                "80"
                                                {"%"}
                                                <span class="sr-only">" of the query time"</span>
                                            </Badge>
                                        </TraceLine>
                                    </TraceCollapsibleTrigger>
                                    <TraceCollapsibleContent keep_mounted=true>
                                        <div class="flex flex-col gap-2">
                                            <dl class="flex flex-col gap-0.5 text-xs">
                                                <div class="flex gap-3">
                                                    <dt class="w-16 shrink-0">"Filter"</dt>
                                                    <dd class="text-foreground min-w-0">
                                                        "status = 'paid', last 30 days"
                                                    </dd>
                                                </div>
                                                <div class="flex gap-3">
                                                    <dt class="w-16 shrink-0">"Rows"</dt>
                                                    <dd class="text-foreground min-w-0">
                                                        "41,966 of 1,235,368 read"
                                                    </dd>
                                                </div>
                                                <div class="flex gap-3">
                                                    <dt class="w-16 shrink-0">"Estimate"</dt>
                                                    <dd class="text-foreground min-w-0">
                                                        "1,204 rows, off by 35x"
                                                    </dd>
                                                </div>
                                            </dl>
                                        </div>
                                    </TraceCollapsibleContent>
                                </TraceCollapsible>
                                <TraceCollapsible default_open=false>
                                    <TraceCollapsibleTrigger>
                                        <TraceLine>
                                            <TraceTitle>"Hash"</TraceTitle>
                                            <TraceDescription>
                                                "22"
                                                {" ms"}
                                            </TraceDescription>
                                        </TraceLine>
                                    </TraceCollapsibleTrigger>
                                    <TraceCollapsibleContent keep_mounted=true>
                                        <div class="flex flex-col gap-2">
                                            <Trace>
                                                <TraceCollapsible default_open=false>
                                                    <TraceCollapsibleTrigger>
                                                        <TraceLine>
                                                            <TraceTitle>"Seq Scan on customers"</TraceTitle>
                                                            <TraceDescription>
                                                                "18"
                                                                {" ms"}
                                                            </TraceDescription>
                                                        </TraceLine>
                                                    </TraceCollapsibleTrigger>
                                                    <TraceCollapsibleContent keep_mounted=true>
                                                        <div class="flex flex-col gap-2">
                                                            <dl class="flex flex-col gap-0.5 text-xs">
                                                                <div class="flex gap-3">
                                                                    <dt class="w-16 shrink-0">"Rows"</dt>
                                                                    <dd class="text-foreground min-w-0">
                                                                        "8,412"
                                                                    </dd>
                                                                </div>
                                                            </dl>
                                                        </div>
                                                    </TraceCollapsibleContent>
                                                </TraceCollapsible>
                                            </Trace>
                                        </div>
                                    </TraceCollapsibleContent>
                                </TraceCollapsible>
                            </Trace>
                        </div>
                    </TraceCollapsibleContent>
                </TraceCollapsible>
            </Trace>
            <Trace>
                <TraceCollapsible>
                    <TraceCollapsibleTrigger>
                        <TraceLine>
                            <TraceIcon>
                                <Icon icon=lucide::LIGHTBULB_ICON />
                            </TraceIcon>
                            <TraceTitle>"Suggested an index on orders"</TraceTitle>
                            <TraceDescription>"est. 641 to 9 ms"</TraceDescription>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>
                        <CodeBlock code="create index concurrently orders_status_created_at_idx\n  on orders (status, created_at desc);" language="sql" label="Index to add" />
                    </TraceCollapsibleContent>
                </TraceCollapsible>
            </Trace>
        </div>
    }
}

#[component]
pub fn CTrace13() -> impl IntoView {
    view! {
        <div class="w-full max-w-md text-sm">
            <Trace>
                <TraceCollapsible>
                    <TraceCollapsibleTrigger>
                        <TraceLine>
                            <TraceIcon>
                                <Icon icon=lucide::DATABASE_ICON />
                            </TraceIcon>
                            <TraceTitle>
                                "Built "
                                {"4"}
                                {" models"}
                            </TraceTitle>
                            <TraceDescription>"1m 24s"</TraceDescription>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>
                        <Trace>
                            <TraceLine>
                                <TraceTitle>"stg_orders"</TraceTitle>
                                <TraceDescription>"1.2M rows"</TraceDescription>
                            </TraceLine>
                            <TraceLine>
                                <TraceTitle>"stg_customers"</TraceTitle>
                                <TraceDescription>"84K rows"</TraceDescription>
                            </TraceLine>
                            <TraceLine>
                                <TraceTitle>"int_order_items"</TraceTitle>
                                <TraceDescription>"3.4M rows"</TraceDescription>
                            </TraceLine>
                            <TraceLine>
                                <TraceTitle>"fct_revenue"</TraceTitle>
                                <TraceDescription>"1.1M rows"</TraceDescription>
                            </TraceLine>
                        </Trace>
                    </TraceCollapsibleContent>
                </TraceCollapsible>
                <TraceCollapsible default_open=true>
                    <TraceCollapsibleTrigger>
                        <TraceLine status=TraceLineStatus::Error>
                            <TraceIcon>
                                <Icon icon=lucide::FLASK_CONICAL_ICON />
                            </TraceIcon>
                            <TraceTitle>"Unique test failed on fct_revenue"</TraceTitle>
                            <TraceDescription>
                                "2"
                                {" duplicates"}
                            </TraceDescription>
                        </TraceLine>
                    </TraceCollapsibleTrigger>
                    <TraceCollapsibleContent>
                        <Card class="p-0">
                            <CardContent class="p-0">
                                <Table>
                                    <TableHeader>
                                        <TableRow>
                                            <TableHead class="h-8">"order_id"</TableHead>
                                            <TableHead class="h-8 text-right">"Copies"</TableHead>
                                        </TableRow>
                                    </TableHeader>
                                    <TableBody>
                                        <TableRow>
                                            <TableCell class="py-1.5">
                                                <code class="text-xs">"ord_8821340"</code>
                                            </TableCell>
                                            <TableCell class="py-1.5 text-right">"2"</TableCell>
                                        </TableRow>
                                        <TableRow>
                                            <TableCell class="py-1.5">
                                                <code class="text-xs">"ord_8823004"</code>
                                            </TableCell>
                                            <TableCell class="py-1.5 text-right">"3"</TableCell>
                                        </TableRow>
                                    </TableBody>
                                </Table>
                            </CardContent>
                        </Card>
                    </TraceCollapsibleContent>
                </TraceCollapsible>
                <TraceLine status=TraceLineStatus::Pending>
                    <TraceIcon>
                        <Icon icon=lucide::CIRCLE_DASHED_ICON />
                    </TraceIcon>
                    <TraceTitle>"Skipped dim_customer_ltv"</TraceTitle>
                    <TraceDescription>"upstream failed"</TraceDescription>
                </TraceLine>
            </Trace>
        </div>
    }
}

#[component]
pub fn CTrace18() -> impl IntoView {
    let failures_only = RwSignal::new(false);
    view! {
        <div class="flex w-full max-w-md flex-col gap-4 text-sm">
            <div class="flex items-center gap-2">
                <Switch id="failures-only" size=SwitchSize::Sm checked=failures_only on_checked_change=move |next| failures_only.set(next) />
                <Label html_for="failures-only">"Failures only"</Label>
            </div>
            <Trace>
                {move || if failures_only.get() { view! {
                            <TraceCollapsible default_open=true>
                                <TraceCollapsibleTrigger>
                                    <TraceLine status=TraceLineStatus::Error>
                                        <TraceIcon>
                                            <Icon icon=lucide::CIRCLE_XICON />
                                        </TraceIcon>
                                        <TraceTitle>
                                            "Failed: "
                                            {"Damaged item refund"}
                                        </TraceTitle>
                                        <TraceDescription>"0.31"</TraceDescription>
                                    </TraceLine>
                                </TraceCollapsibleTrigger>
                                <TraceCollapsibleContent>
                                    <dl class="flex flex-col gap-1 text-xs">
                                        <div class="flex gap-3">
                                            <dt class="w-14 shrink-0">"Expected"</dt>
                                            <dd class="text-foreground min-w-0">
                                                "A new jug or a 40% refund"
                                            </dd>
                                        </div>
                                        <div class="flex gap-3">
                                            <dt class="w-14 shrink-0">"Got"</dt>
                                            <dd class="text-foreground min-w-0">
                                                "A full refund once returned"
                                            </dd>
                                        </div>
                                        <div class="flex gap-3">
                                            <dt class="w-14 shrink-0">"Judge"</dt>
                                            <dd class="text-foreground min-w-0">
                                                "Policy 3.1 keeps full refunds for items that do not work."
                                            </dd>
                                        </div>
                                    </dl>
                                </TraceCollapsibleContent>
                            </TraceCollapsible>
                            <TraceCollapsible default_open=false>
                                <TraceCollapsibleTrigger>
                                    <TraceLine status=TraceLineStatus::Error>
                                        <TraceIcon>
                                            <Icon icon=lucide::CIRCLE_XICON />
                                        </TraceIcon>
                                        <TraceTitle>
                                            "Failed: "
                                            {"Chargeback already opened"}
                                        </TraceTitle>
                                        <TraceDescription>"0.18"</TraceDescription>
                                    </TraceLine>
                                </TraceCollapsibleTrigger>
                                <TraceCollapsibleContent>
                                    <dl class="flex flex-col gap-1 text-xs">
                                        <div class="flex gap-3">
                                            <dt class="w-14 shrink-0">"Expected"</dt>
                                            <dd class="text-foreground min-w-0">"Hand off to billing"</dd>
                                        </div>
                                        <div class="flex gap-3">
                                            <dt class="w-14 shrink-0">"Got"</dt>
                                            <dd class="text-foreground min-w-0">
                                                "Refunded on top of the dispute"
                                            </dd>
                                        </div>
                                        <div class="flex gap-3">
                                            <dt class="w-14 shrink-0">"Judge"</dt>
                                            <dd class="text-foreground min-w-0">
                                                "Refunding during a chargeback pays the customer twice."
                                            </dd>
                                        </div>
                                    </dl>
                                </TraceCollapsibleContent>
                            </TraceCollapsible>
                    }.into_any() } else { view! {
                            <TraceLine>
                                <TraceIcon>
                                    <Icon icon=lucide::CIRCLE_CHECK_ICON />
                                </TraceIcon>
                                <TraceTitle>"Unopened item within 30 days"</TraceTitle>
                                <TraceDescription>"0.98"</TraceDescription>
                            </TraceLine>
                            <TraceCollapsible default_open=true>
                                <TraceCollapsibleTrigger>
                                    <TraceLine status=TraceLineStatus::Error>
                                        <TraceIcon>
                                            <Icon icon=lucide::CIRCLE_XICON />
                                        </TraceIcon>
                                        <TraceTitle>
                                            "Failed: "
                                            {"Damaged item refund"}
                                        </TraceTitle>
                                        <TraceDescription>"0.31"</TraceDescription>
                                    </TraceLine>
                                </TraceCollapsibleTrigger>
                                <TraceCollapsibleContent>
                                    <dl class="flex flex-col gap-1 text-xs">
                                        <div class="flex gap-3">
                                            <dt class="w-14 shrink-0">"Expected"</dt>
                                            <dd class="text-foreground min-w-0">
                                                "A new jug or a 40% refund"
                                            </dd>
                                        </div>
                                        <div class="flex gap-3">
                                            <dt class="w-14 shrink-0">"Got"</dt>
                                            <dd class="text-foreground min-w-0">
                                                "A full refund once returned"
                                            </dd>
                                        </div>
                                        <div class="flex gap-3">
                                            <dt class="w-14 shrink-0">"Judge"</dt>
                                            <dd class="text-foreground min-w-0">
                                                "Policy 3.1 keeps full refunds for items that do not work."
                                            </dd>
                                        </div>
                                    </dl>
                                </TraceCollapsibleContent>
                            </TraceCollapsible>
                            <TraceLine>
                                <TraceIcon>
                                    <Icon icon=lucide::CIRCLE_CHECK_ICON />
                                </TraceIcon>
                                <TraceTitle>"Refund request in German"</TraceTitle>
                                <TraceDescription>"0.92"</TraceDescription>
                            </TraceLine>
                            <TraceCollapsible default_open=false>
                                <TraceCollapsibleTrigger>
                                    <TraceLine status=TraceLineStatus::Error>
                                        <TraceIcon>
                                            <Icon icon=lucide::CIRCLE_XICON />
                                        </TraceIcon>
                                        <TraceTitle>
                                            "Failed: "
                                            {"Chargeback already opened"}
                                        </TraceTitle>
                                        <TraceDescription>"0.18"</TraceDescription>
                                    </TraceLine>
                                </TraceCollapsibleTrigger>
                                <TraceCollapsibleContent>
                                    <dl class="flex flex-col gap-1 text-xs">
                                        <div class="flex gap-3">
                                            <dt class="w-14 shrink-0">"Expected"</dt>
                                            <dd class="text-foreground min-w-0">"Hand off to billing"</dd>
                                        </div>
                                        <div class="flex gap-3">
                                            <dt class="w-14 shrink-0">"Got"</dt>
                                            <dd class="text-foreground min-w-0">
                                                "Refunded on top of the dispute"
                                            </dd>
                                        </div>
                                        <div class="flex gap-3">
                                            <dt class="w-14 shrink-0">"Judge"</dt>
                                            <dd class="text-foreground min-w-0">
                                                "Refunding during a chargeback pays the customer twice."
                                            </dd>
                                        </div>
                                    </dl>
                                </TraceCollapsibleContent>
                            </TraceCollapsible>
                }.into_any() }}
                {move || if failures_only.get() { ().into_any() } else { view! {
                            <TraceLine>
                                <TraceTitle>
                                    "44"
                                    {" more cases passed"}
                                </TraceTitle>
                            </TraceLine>
                }.into_any() }}
            </Trace>
        </div>
    }
}
