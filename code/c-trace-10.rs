use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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
