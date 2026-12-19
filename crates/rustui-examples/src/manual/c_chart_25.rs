use leptos::prelude::*;
use rustui::*;

fn data() -> Vec<ChartRow> {
    chart_rows! {
        name, score, fill;
        "mobile", 58, "url(#chart28-mobile)";
        "desktop", 76, "url(#chart28-desktop)";
        "api", 92, "url(#chart28-api)";
    }
}

fn config() -> ChartConfig {
    ChartConfig::new()
        .entry("score", ChartEntry::new("Score"))
        .entry("mobile", ChartEntry::new("Mobile").color("var(--chart-4)"))
        .entry("desktop", ChartEntry::new("Desktop").color("var(--chart-2)"))
        .entry("api", ChartEntry::new("API").color("var(--chart-1)"))
}

fn tooltip_row(item: ChartTooltipItem) -> impl IntoView {
    let label = config().label(&item.name).unwrap_or(&item.name).to_string();
    view! {
        <div class="flex w-full items-center justify-between gap-2">
            <div class="flex items-center gap-1.5">
                <div class="h-2.5 w-2.5 shrink-0 rounded-xs bg-(--color-bg)" style=format!("--color-bg:var(--color-{})", item.name) />
                <span class="text-muted-foreground">{label}</span>
            </div>
            <span class="text-foreground font-semibold tabular-nums">
                {item.value.to_string()}
                "/100"
            </span>
        </div>
    }
}

#[component]
pub fn CChart25() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs">
            <CardHeader class="items-center pb-0">
                <CardTitle>"Lighthouse Scores"</CardTitle>
                <CardDescription>"Performance audit by platform"</CardDescription>
            </CardHeader>
            <CardContent class="flex-1 pb-0">
                <ChartContainer config=config() class="mx-auto aspect-square max-h-[300px]">
                    <RadialBarChart data=data() inner_radius=35 outer_radius=110 bar_size=22>
                        <defs>
                            {["mobile", "desktop", "api"]
                                .map(|key| {
                                    view! {
                                        <linearGradient id=format!("chart28-{key}") x1="0" y1="0" x2="1" y2="0">
                                            <stop
                                                offset="0%"
                                                stop-color=format!("var(--color-{key})")
                                                stop-opacity="0.5"
                                            />
                                            <stop
                                                offset="100%"
                                                stop-color=format!("var(--color-{key})")
                                                stop-opacity="1"
                                            />
                                        </linearGradient>
                                    }
                                })
                                .into_iter()
                                .collect_view()}
                            <filter id="chart28-glow" x="-15%" y="-15%" width="130%" height="130%">
                                <feGaussianBlur stdDeviation="3" result="blur" />
                                <feComposite in="SourceGraphic" in2="blur" operator="over" />
                            </filter>
                        </defs>
                        <ChartTooltip>
                            <ChartTooltipContent class="min-w-40 gap-2.5" name_key="name" formatter=tooltip_row />
                        </ChartTooltip>
                        <PolarAngleAxis
                            axis_type=AxisType::Number
                            domain=[AxisBound::Value(0.0), AxisBound::Value(100.0)]
                            tick=false
                        />
                        <RadialBar
                            data_key="score"
                            background=true
                            corner_radius=10
                            label=ChartPaint::new().fill("#fff").font_size(11).font_weight(600)
                            paint=ChartPaint::new().filter("url(#chart28-glow)")
                        />
                        <ChartLegend>
                            <ChartLegendContent name_key="name" class="-translate-y-2" />
                        </ChartLegend>
                    </RadialBarChart>
                </ChartContainer>
            </CardContent>
        </Card>
    }
}
