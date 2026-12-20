use leptos::prelude::*;
use rustui::*;

fn data() -> Vec<ChartRow> {
    chart_rows! {
        month, forecast, forecastArea;
        "January", 2600, 2600;
        "February", 4200, 4200;
        "March", 2400, 2400;
        "April", 5000, 5000;
        "May", 2800, 2800;
        "June", 5800, 5800;
        "July", 3200, 3200;
        "August", 6200, 6200;
        "September", 3800, 3800;
    }
}

fn config() -> ChartConfig {
    ChartConfig::new()
        .entry("forecast", ChartEntry::new("Forecast").color("var(--chart-4)"))
        .entry("forecastArea", ChartEntry::new("Forecast").color("var(--chart-4)"))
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
                <div class="rounded-xs h-2.5 w-2.5 shrink-0 bg-(--color-bg)" style=format!("--color-bg:var(--color-{})", item.name) />
                <span class="text-muted-foreground">{label}</span>
            </div>
            <span class="text-foreground font-semibold tabular-nums">"$" {amount}</span>
        </div>
    }
}

#[component]
pub fn CChart17() -> impl IntoView {
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>"Sales Forecast"</CardTitle>
                <CardDescription>"Projected sales performance with trends"</CardDescription>
            </CardHeader>
            <CardContent>
                <ChartContainer config=config()>
                    <ComposedChart data=data() margin=ChartMargin::new(20.0, 0.0, 0.0, 0.0)>
                        <defs>
                            <pattern id="chart17-forecast-stripe" patternUnits="userSpaceOnUse" width="6" height="6">
                                <rect width="6" height="6" fill="var(--color-forecast)" opacity="0.04" />
                                <path
                                    d="M0,6 L6,0"
                                    stroke="var(--color-forecast)"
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
                        <ChartTooltip>
                            <ChartTooltipContent
                                indicator=ChartIndicator::Dot
                                class="min-w-40 gap-2.5"
                                label_formatter=tooltip_title
                                formatter=tooltip_row
                            />
                        </ChartTooltip>
                        <ChartLegend>
                            <ChartLegendContent />
                        </ChartLegend>
                        <Area
                            data_key="forecastArea"
                            curve=CurveType::Natural
                            fill="url(#chart17-forecast-stripe)"
                            stroke="none"
                            connect_nulls=true
                            in_legend=false
                            in_tooltip=false
                        />
                        <Line
                            data_key="forecast"
                            curve=CurveType::Natural
                            stroke="var(--color-forecast)"
                            stroke_width=2.5
                            dot=false
                            connect_nulls=true
                        />
                    </ComposedChart>
                </ChartContainer>
            </CardContent>
        </Card>
    }
}
