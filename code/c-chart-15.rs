use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

fn data() -> Vec<ChartRow> {
    chart_rows! {
        month, connections;
        "January", 48;
        "February", 62;
        "March", 62;
        "April", 85;
        "May", 85;
        "June", 110;
        "July", 110;
        "August", 135;
    }
}

fn config() -> ChartConfig {
    ChartConfig::new().entry("connections", ChartEntry::new("Connections").color("var(--chart-2)"))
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
pub fn CChart15() -> impl IntoView {
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>
                    "Active Connections"
                    <Badge variant=BadgeVariant::SuccessLight class="ml-2">
                        <Icon icon=lucide::TRENDING_UP_ICON decorative=false attr:aria-hidden="true" />
                        "+257%"
                    </Badge>
                </CardTitle>
                <CardDescription>"Server connection pool over time"</CardDescription>
            </CardHeader>
            <CardContent>
                <ChartContainer config=config()>
                    <AreaChart data=data() margin=ChartMargin::new(20.0, 2.0, 0.0, 2.0)>
                        <defs>
                            <pattern id="chart15-dot-pattern" patternUnits="userSpaceOnUse" width="5" height="5">
                                <rect width="5" height="5" fill="var(--color-connections)" opacity="0.08" />
                                <circle cx="2.5" cy="2.5" r="1" fill="var(--color-connections)" opacity="0.5" />
                            </pattern>
                            <linearGradient id="chart15-stroke-grad" x1="0" y1="0" x2="1" y2="0">
                                <stop offset="0%" stop-color="var(--color-connections)" stop-opacity="0.4" />
                                <stop offset="100%" stop-color="var(--color-connections)" stop-opacity="1" />
                            </linearGradient>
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
                            data_key="connections"
                            curve=CurveType::StepAfter
                            fill="url(#chart15-dot-pattern)"
                            stroke="var(--color-connections)"
                            stroke_width=2
                        />
                    </AreaChart>
                </ChartContainer>
            </CardContent>
        </Card>
    }
}
