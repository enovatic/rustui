use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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
