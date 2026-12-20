use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

fn data() -> Vec<ChartRow> {
    chart_rows! {
        month, visitors;
        "January", 2400;
        "February", 2850;
        "March", 2600;
        "April", 3100;
        "May", 2900;
        "June", 3400;
    }
}

fn config() -> ChartConfig {
    ChartConfig::new().entry("visitors", ChartEntry::new("Visitors").color("var(--chart-1)"))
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
pub fn CChart13() -> impl IntoView {
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>
                    "Website Traffic"
                    <Badge variant=BadgeVariant::SuccessLight class="ml-2">
                        <Icon icon=lucide::TRENDING_UP_ICON decorative=false attr:aria-hidden="true" />
                        "+24.5%"
                    </Badge>
                </CardTitle>
                <CardDescription>"Monthly unique visitor trends"</CardDescription>
            </CardHeader>
            <CardContent>
                <ChartContainer config=config()>
                    <AreaChart data=data() margin=ChartMargin::new(20.0, 0.0, 0.0, 0.0)>
                        <defs>
                            <linearGradient id="chart13-gradient" x1="0" y1="0" x2="0" y2="1">
                                <stop offset="5%" stop-color="var(--color-visitors)" stop-opacity="0.5" />
                                <stop offset="95%" stop-color="var(--color-visitors)" stop-opacity="0.05" />
                            </linearGradient>
                            <pattern id="chart13-stripe" patternUnits="userSpaceOnUse" width="6" height="6">
                                <path
                                    d="M0,6 L6,0"
                                    stroke="var(--color-visitors)"
                                    stroke-width="0.8"
                                    opacity="0.15"
                                />
                            </pattern>
                        </defs>
                        <CartesianGrid vertical=false stroke_dasharray="3 3" />
                        <XAxis
                            data_key="month"
                            tick_line=false
                            axis_line=false
                            tick_margin=8
                            tick_formatter=short_month
                        />
                        <ChartTooltip cursor=false>
                            <ChartTooltipContent
                                indicator=ChartIndicator::Dot
                                class="min-w-40 gap-2.5"
                                label_formatter=tooltip_title
                                formatter=tooltip_row
                            />
                        </ChartTooltip>
                        <Area
                            data_key="visitors"
                            curve=CurveType::Natural
                            fill="url(#chart13-gradient)"
                            stroke="var(--color-visitors)"
                            stroke_width=2
                        />
                    </AreaChart>
                </ChartContainer>
            </CardContent>
        </Card>
    }
}
