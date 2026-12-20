use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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
