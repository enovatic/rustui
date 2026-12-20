use leptos::prelude::*;
use rustui::*;

fn data() -> Vec<ChartRow> {
    chart_rows! {
        source, visits, fill;
        "direct", 4200, "var(--color-direct)";
        "search", 3600, "var(--color-search)";
        "social", 2800, "var(--color-social)";
        "email", 1900, "var(--color-email)";
        "referral", 1400, "var(--color-referral)";
    }
}

fn config() -> ChartConfig {
    ChartConfig::new()
        .entry("visits", ChartEntry::new("Visits"))
        .entry("direct", ChartEntry::new("Direct").color("var(--chart-1)"))
        .entry("search", ChartEntry::new("Search").color("var(--chart-2)"))
        .entry("social", ChartEntry::new("Social").color("var(--chart-3)"))
        .entry("email", ChartEntry::new("Email").color("var(--chart-4)"))
        .entry("referral", ChartEntry::new("Referral").color("var(--chart-5)"))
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
pub fn CChart19() -> impl IntoView {
    let total: f64 = data().iter().filter_map(|row| row.get("visits").number()).sum();

    view! {
        <Card class="w-full max-w-xs">
            <CardHeader class="items-center pb-0">
                <CardTitle>"Traffic Sources"</CardTitle>
                <CardDescription>"Where your visitors come from"</CardDescription>
            </CardHeader>
            <CardContent class="flex-1 pb-0">
                <ChartContainer config=config() class="mx-auto aspect-square max-h-[280px]">
                    <PieChart>
                        <defs>
                            <filter id="chart19-3d" x="-20%" y="-20%" width="140%" height="140%">
                                <feDropShadow dx="0" dy="8" stdDeviation="5" flood-opacity="0.2" />
                            </filter>
                            <linearGradient id="gradient-direct" x1="0" y1="0" x2="0" y2="1">
                                <stop offset="0%" stop-color="var(--chart-1)" stop-opacity="1" />
                                <stop offset="100%" stop-color="var(--chart-1)" stop-opacity="0.8" />
                            </linearGradient>
                            <linearGradient id="gradient-search" x1="0" y1="0" x2="0" y2="1">
                                <stop offset="0%" stop-color="var(--chart-2)" stop-opacity="1" />
                                <stop offset="100%" stop-color="var(--chart-2)" stop-opacity="0.8" />
                            </linearGradient>
                            <linearGradient id="gradient-social" x1="0" y1="0" x2="0" y2="1">
                                <stop offset="0%" stop-color="var(--chart-3)" stop-opacity="1" />
                                <stop offset="100%" stop-color="var(--chart-3)" stop-opacity="0.8" />
                            </linearGradient>
                            <linearGradient id="gradient-email" x1="0" y1="0" x2="0" y2="1">
                                <stop offset="0%" stop-color="var(--chart-4)" stop-opacity="1" />
                                <stop offset="100%" stop-color="var(--chart-4)" stop-opacity="0.8" />
                            </linearGradient>
                            <linearGradient id="gradient-referral" x1="0" y1="0" x2="0" y2="1">
                                <stop offset="0%" stop-color="var(--chart-5)" stop-opacity="1" />
                                <stop offset="100%" stop-color="var(--chart-5)" stop-opacity="0.8" />
                            </linearGradient>
                        </defs>
                        <ChartTooltip>
                            <ChartTooltipContent class="min-w-40 gap-2.5" formatter=tooltip_row />
                        </ChartTooltip>
                        <Pie
                            data=data()
                            data_key="visits"
                            name_key="source"
                            inner_radius=65
                            outer_radius=95
                            corner_radius=8
                            padding_angle=4
                            stroke="var(--background)"
                            stroke_width=4
                            paint=ChartPaint::new().style("filter:url(#chart19-3d)")
                            cell_fill=|row: ChartRow| format!("url(#gradient-{})", row.get("source"))
                        >
                            <ChartLabel content=move |center: PolarBox| {
                                view! {
                                    <text x=center.cx y=center.cy text-anchor="middle" dominant-baseline="middle">
                                        <tspan x=center.cx y=center.cy class="fill-foreground text-3xl font-bold tabular-nums">
                                            {format!("{:.1}k", total / 1000.0)}
                                        </tspan>
                                        <tspan x=center.cx y=center.cy + 22.0 class="fill-muted-foreground text-xs">
                                            "Total Visits"
                                        </tspan>
                                    </text>
                                }
                            } />
                        </Pie>
                    </PieChart>
                </ChartContainer>
            </CardContent>
        </Card>
    }
}
