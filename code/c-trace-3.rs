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
