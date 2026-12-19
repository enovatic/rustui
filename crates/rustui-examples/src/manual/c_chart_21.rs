use leptos::prelude::*;
use rustui::*;

fn data() -> Vec<ChartRow> {
    chart_rows! {
        priority, bugs, fill;
        "critical", 14, "url(#chart22-critical-pattern)";
        "high", 28, "var(--color-high)";
        "medium", 42, "url(#chart22-medium-pattern)";
        "low", 36, "var(--color-low)";
    }
}

fn config() -> ChartConfig {
    ChartConfig::new()
        .entry("bugs", ChartEntry::new("Bugs"))
        .entry("critical", ChartEntry::new("Critical").color("var(--destructive)"))
        .entry("high", ChartEntry::new("High").color("var(--chart-4)"))
        .entry("medium", ChartEntry::new("Medium").color("var(--chart-3)"))
        .entry("low", ChartEntry::new("Low").color("var(--chart-5)"))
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
pub fn CChart21() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs">
            <CardHeader class="items-center pb-0">
                <CardTitle>"Bug Priority"</CardTitle>
                <CardDescription>"Open issues by severity level"</CardDescription>
            </CardHeader>
            <CardContent class="flex-1 pb-0">
                <ChartContainer config=config() class="mx-auto aspect-square max-h-[300px]">
                    <PieChart>
                        <defs>
                            <pattern id="chart22-critical-pattern" patternUnits="userSpaceOnUse" width="6" height="6">
                                <rect width="6" height="6" fill="var(--destructive)" opacity="0.3" />
                                <path
                                    d="M0,6 L6,0 M-2,2 L2,-2 M4,8 L8,4"
                                    stroke="var(--destructive)"
                                    stroke-width="1.5"
                                    opacity="0.9"
                                />
                            </pattern>
                            <pattern id="chart22-medium-pattern" patternUnits="userSpaceOnUse" width="5" height="5">
                                <rect width="5" height="5" fill="var(--chart-3)" opacity="0.2" />
                                <circle cx="2.5" cy="2.5" r="1.2" fill="var(--chart-3)" opacity="0.7" />
                            </pattern>
                        </defs>
                        <ChartTooltip>
                            <ChartTooltipContent class="min-w-40 gap-2.5" formatter=tooltip_row />
                        </ChartTooltip>
                        <ChartLegend>
                            <ChartLegendContent name_key="priority" class="-translate-y-2" />
                        </ChartLegend>
                        <Pie
                            data=data()
                            data_key="bugs"
                            name_key="priority"
                            inner_radius=40
                            corner_radius=4
                            padding_angle=3
                            stroke="var(--background)"
                            stroke_width=3
                            cell_fill=|row: ChartRow| row.get("fill").to_string()
                        />
                    </PieChart>
                </ChartContainer>
            </CardContent>
        </Card>
    }
}
