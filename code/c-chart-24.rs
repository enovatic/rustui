use leptos::prelude::*;
use rustui::*;

fn data() -> Vec<ChartRow> {
    chart_rows! {
        metric, value;
        "Speed", 88;
        "Reliability", 94;
        "Scalability", 72;
        "Cost", 68;
        "Security", 82;
        "DX", 78;
    }
}

fn config() -> ChartConfig {
    ChartConfig::new().entry("value", ChartEntry::new("Score").color("var(--chart-2)"))
}

#[component]
pub fn CChart24() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs">
            <CardHeader class="items-center pb-0">
                <CardTitle>"Infrastructure Score"</CardTitle>
                <CardDescription>"Platform performance metrics"</CardDescription>
            </CardHeader>
            <CardContent class="flex-1 pb-0">
                <ChartContainer config=config() class="mx-auto aspect-square max-h-[280px]">
                    <RadarChart data=data()>
                        <defs>
                            <linearGradient id="chart25-fill" x1="0" y1="0" x2="1" y2="1">
                                <stop offset="0%" stop-color="var(--color-value)" stop-opacity="0.45" />
                                <stop offset="100%" stop-color="var(--color-value)" stop-opacity="0.1" />
                            </linearGradient>
                            <filter id="chart25-glow" x="-15%" y="-15%" width="130%" height="130%">
                                <feGaussianBlur stdDeviation="5" result="blur" />
                                <feComposite in="SourceGraphic" in2="blur" operator="over" />
                            </filter>
                        </defs>
                        <ChartTooltip>
                            <ChartTooltipContent />
                        </ChartTooltip>
                        <PolarAngleAxis data_key="metric" tick=ChartPaint::new().font_size(11) />
                        <PolarGrid stroke_dasharray="3 3" />
                        <PolarRadiusAxis
                            angle=90
                            domain=[AxisBound::Value(0.0), AxisBound::Value(100.0)]
                            tick=false
                            axis_line=false
                        />
                        <Radar
                            data_key="value"
                            fill="url(#chart25-fill)"
                            stroke="var(--color-value)"
                            stroke_width=2.5
                            dot=ChartPaint::new().r(4).fill("var(--background)").stroke_width(2.5).stroke("var(--color-value)")
                            paint=ChartPaint::new().filter("url(#chart25-glow)")
                        />
                    </RadarChart>
                </ChartContainer>
            </CardContent>
        </Card>
    }
}
