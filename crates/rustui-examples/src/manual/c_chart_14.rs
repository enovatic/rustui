use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

fn data() -> Vec<ChartRow> {
    chart_rows! {
        month, organic, paid, referral;
        "January", 1200, 580, 320;
        "February", 1450, 620, 380;
        "March", 1380, 540, 420;
        "April", 1650, 710, 460;
        "May", 1520, 680, 390;
        "June", 1800, 750, 510;
    }
}

fn config() -> ChartConfig {
    ChartConfig::new()
        .entry("organic", ChartEntry::new("Organic").color("var(--chart-1)"))
        .entry("paid", ChartEntry::new("Paid").color("var(--chart-2)"))
        .entry("referral", ChartEntry::new("Referral").color("var(--chart-3)"))
}

fn short_month(month: ChartValue) -> String {
    month.to_string().chars().take(3).collect()
}

fn tooltip_title(month: String) -> impl IntoView {
    view! {
        <div class="border-border/50 mb-0.5 border-b pb-2">
            <span class="text-xs font-medium">
                {month} " 2024"
            </span>
        </div>
    }
}

fn tooltip_row(item: ChartTooltipItem) -> impl IntoView {
    let label = config().label(&item.name).unwrap_or(&item.name).to_string();
    let amount = NumberFormat::default().format(item.value.number().unwrap_or_default(), "en-US");
    view! {
        <div class="flex w-full items-center justify-between gap-2">
            <div class="flex items-center gap-1.5">
                <div class="h-2.5 w-2.5 shrink-0 rounded-xs bg-(--color-bg)" style=format!("--color-bg:var(--color-{})", item.name) />
                <span class="text-muted-foreground">{label}</span>
            </div>
            <span class="text-foreground font-semibold tabular-nums">{amount}</span>
        </div>
    }
}

#[component]
pub fn CChart14() -> impl IntoView {
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>
                    "Traffic Sources"
                    <Badge variant=BadgeVariant::SuccessLight class="ml-2">
                        <Icon icon=lucide::TRENDING_UP_ICON decorative=false attr:aria-hidden="true" />
                        "+18.3%"
                    </Badge>
                </CardTitle>
                <CardDescription>"Visitor acquisition by channel"</CardDescription>
            </CardHeader>
            <CardContent>
                <ChartContainer config=config()>
                    <AreaChart data=data() margin=ChartMargin::new(20.0, 0.0, 0.0, 0.0)>
                        <defs>
                            {["organic", "paid", "referral"]
                                .map(|key| {
                                    view! {
                                        <linearGradient id=format!("chart14-{key}") x1="0" y1="0" x2="0" y2="1">
                                            <stop
                                                offset="5%"
                                                stop-color=format!("var(--color-{key})")
                                                stop-opacity="0.5"
                                            />
                                            <stop
                                                offset="95%"
                                                stop-color=format!("var(--color-{key})")
                                                stop-opacity="0.1"
                                            />
                                        </linearGradient>
                                    }
                                })
                                .into_iter()
                                .collect_view()}
                        </defs>
                        <CartesianGrid vertical=false stroke_dasharray="3 3" />
                        <XAxis
                            data_key="month"
                            tick_line=false
                            axis_line=false
                            tick_margin=8
                            tick_formatter=short_month
                        />
                        <ChartTooltip>
                            <ChartTooltipContent
                                indicator=ChartIndicator::Dot
                                class="min-w-40 gap-2.5"
                                label_formatter=tooltip_title
                                formatter=tooltip_row
                            />
                        </ChartTooltip>
                        <Area
                            data_key="referral"
                            curve=CurveType::Natural
                            stack_id="1"
                            fill="url(#chart14-referral)"
                            fill_opacity=0.4
                            stroke="var(--color-referral)"
                            stroke_width=0.8
                            stroke_dasharray="3 3"
                        />
                        <Area
                            data_key="paid"
                            curve=CurveType::Natural
                            stack_id="1"
                            fill="url(#chart14-paid)"
                            fill_opacity=0.4
                            stroke="var(--color-paid)"
                            stroke_width=0.8
                            stroke_dasharray="3 3"
                        />
                        <Area
                            data_key="organic"
                            curve=CurveType::Natural
                            stack_id="1"
                            fill="url(#chart14-organic)"
                            fill_opacity=0.4
                            stroke="var(--color-organic)"
                            stroke_width=2
                        />
                    </AreaChart>
                </ChartContainer>
            </CardContent>
        </Card>
    }
}
