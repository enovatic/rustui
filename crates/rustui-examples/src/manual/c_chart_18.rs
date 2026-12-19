use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

fn data() -> Vec<ChartRow> {
    chart_rows! {
        month, api, webhook;
        "January", 1820, 1640;
        "February", 2340, 2160;
        "March", 1960, 1880;
        "April", 2780, 2540;
        "May", 2100, 1920;
        "June", 3120, 2880;
        "July", 2540, 2320;
        "August", 3480, 3160;
        "September", 2860, 2580;
        "October", 2420, 2140;
        "November", 3240, 2960;
        "December", 2680, 2440;
    }
}

fn config() -> ChartConfig {
    ChartConfig::new()
        .entry("api", ChartEntry::new("API Calls").color("var(--chart-1)"))
        .entry("webhook", ChartEntry::new("Webhooks").color("var(--chart-3)"))
}

/// Hachures croisées, une trame par série.
fn crosshatch_pattern(series: &'static str, color: &'static str) -> impl IntoView {
    view! {
        <pattern id=format!("chart18-crosshatch-{series}") x="0" y="0" width="8" height="8" patternUnits="userSpaceOnUse">
            <path d="M0,8 L8,0" stroke=color stroke-width="0.8" opacity="0.4" />
            <path d="M0,0 L8,8" stroke=color stroke-width="0.8" opacity="0.2" />
        </pattern>
    }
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
pub fn CChart18() -> impl IntoView {
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>
                    "Request Volume"
                    <Badge variant=BadgeVariant::SuccessLight class="ml-2">
                        <Icon icon=lucide::TRENDING_UP_ICON decorative=false attr:aria-hidden="true" />
                        "+12.8%"
                    </Badge>
                </CardTitle>
                <CardDescription>"API and webhook traffic over 12 months"</CardDescription>
            </CardHeader>
            <CardContent>
                <ChartContainer config=config()>
                    <AreaChart data=data() margin=ChartMargin::new(20.0, 0.0, 0.0, 0.0)>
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
                        <defs>
                            {crosshatch_pattern("api", "var(--chart-1)")} {crosshatch_pattern("webhook", "var(--chart-3)")}
                        </defs>
                        <Area
                            data_key="webhook"
                            curve=CurveType::Natural
                            fill="url(#chart18-crosshatch-webhook)"
                            fill_opacity=0.5
                            stroke="var(--color-webhook)"
                            stack_id="a"
                            stroke_width=1
                        />
                        <Area
                            data_key="api"
                            curve=CurveType::Natural
                            fill="url(#chart18-crosshatch-api)"
                            fill_opacity=0.5
                            stroke="var(--color-api)"
                            stack_id="a"
                            stroke_width=1
                        />
                    </AreaChart>
                </ChartContainer>
            </CardContent>
        </Card>
    }
}
