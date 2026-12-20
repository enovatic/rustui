use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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
