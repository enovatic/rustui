use leptos::prelude::*;
use rustui::*;

fn data() -> Vec<ChartRow> {
    chart_rows! {
        plan, users, fill;
        "free", 12800, "var(--color-free)";
        "starter", 5400, "var(--color-starter)";
        "pro", 3600, "var(--color-pro)";
        "enterprise", 1200, "var(--color-enterprise)";
    }
}

fn config() -> ChartConfig {
    ChartConfig::new()
        .entry("users", ChartEntry::new("Users"))
        .entry("free", ChartEntry::new("Free").color("var(--chart-5)"))
        .entry("starter", ChartEntry::new("Starter").color("var(--chart-3)"))
        .entry("pro", ChartEntry::new("Pro").color("var(--chart-2)"))
        .entry("enterprise", ChartEntry::new("Enterprise").color("var(--chart-1)"))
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
pub fn CChart22() -> impl IntoView {
    let users: Vec<f64> = data().iter().filter_map(|row| row.get("users").number()).collect();
    let total: f64 = users.iter().sum();
    let paid_users = total - users[0];
    let conversion_rate = format!("{:.1}", paid_users / total * 100.0);

    view! {
        <Card class="w-full max-w-xs">
            <CardHeader class="items-center pb-0">
                <CardTitle>"Conversion Funnel"</CardTitle>
                <CardDescription>
                    {conversion_rate}
                    "% of users are on paid plans"
                </CardDescription>
            </CardHeader>
            <CardContent class="flex-1 pb-0">
                <ChartContainer config=config() class="mx-auto aspect-square max-h-[300px]">
                    <PieChart>
                        <ChartTooltip>
                            <ChartTooltipContent class="min-w-40 gap-2.5" formatter=tooltip_row />
                        </ChartTooltip>
                        <ChartLegend>
                            <ChartLegendContent name_key="plan" class="-translate-y-2" />
                        </ChartLegend>
                        <Pie
                            data=data()
                            data_key="users"
                            name_key="plan"
                            inner_radius=55
                            corner_radius=5
                            padding_angle=3
                            stroke="var(--background)"
                            stroke_width=3
                            active_shape=|sector: SectorShape| SectorShape {
                                outer_radius: sector.outer_radius + 10.0,
                                ..sector
                            }
                        >
                            <ChartLabel content=move |center: PolarBox| {
                                view! {
                                    <text x=center.cx y=center.cy text-anchor="middle" dominant-baseline="middle">
                                        <tspan x=center.cx y=center.cy class="fill-foreground text-2xl font-bold tabular-nums">
                                            {NumberFormat::default().format(paid_users, "en-US")}
                                        </tspan>
                                        <tspan x=center.cx y=center.cy + 20.0 class="fill-muted-foreground text-xs">
                                            "Paid Users"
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
