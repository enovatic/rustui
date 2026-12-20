use leptos::prelude::*;
use rustui::*;

fn data() -> Vec<ChartRow> {
    chart_rows! {
        status, count, fill;
        "completed", 186, "var(--color-completed)";
        "inProgress", 94, "var(--color-inProgress)";
        "pending", 62, "var(--color-pending)";
        "cancelled", 28, "var(--color-cancelled)";
    }
}

fn config() -> ChartConfig {
    ChartConfig::new()
        .entry("count", ChartEntry::new("Tasks"))
        .entry("completed", ChartEntry::new("Completed").color("var(--chart-1)"))
        .entry("inProgress", ChartEntry::new("In Progress").color("var(--chart-2)"))
        .entry("pending", ChartEntry::new("Pending").color("var(--chart-3)"))
        .entry("cancelled", ChartEntry::new("Cancelled").color("var(--chart-5)"))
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
pub fn CChart20() -> impl IntoView {
    let counts: Vec<f64> = data().iter().filter_map(|row| row.get("count").number()).collect();
    let completion_rate = (counts[0] / counts.iter().sum::<f64>() * 100.0).round();

    view! {
        <Card class="w-full max-w-xs">
            <CardHeader class="items-center pb-0">
                <CardTitle>"Task Status"</CardTitle>
                <CardDescription>"Current sprint task breakdown"</CardDescription>
            </CardHeader>
            <CardContent class="flex-1 pb-0">
                <ChartContainer config=config() class="mx-auto aspect-square max-h-[280px]">
                    <PieChart>
                        <ChartTooltip>
                            <ChartTooltipContent class="min-w-40 gap-2.5" formatter=tooltip_row />
                        </ChartTooltip>
                        <ChartLegend>
                            <ChartLegendContent name_key="status" class="-translate-y-2" />
                        </ChartLegend>
                        <Pie
                            data=data()
                            data_key="count"
                            name_key="status"
                            inner_radius=60
                            corner_radius=5
                            padding_angle=3
                            stroke="var(--background)"
                            stroke_width=3
                        >
                            <ChartLabel content=move |center: PolarBox| {
                                view! {
                                    <text x=center.cx y=center.cy text-anchor="middle" dominant-baseline="middle">
                                        <tspan x=center.cx y=center.cy class="fill-foreground text-3xl font-bold tabular-nums">
                                            {completion_rate} "%"
                                        </tspan>
                                        <tspan x=center.cx y=center.cy + 22.0 class="fill-muted-foreground text-xs">
                                            "Completed"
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
