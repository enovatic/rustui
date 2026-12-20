use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

fn data() -> Vec<ChartRow> {
    chart_rows! {
        month, desktop, mobile;
        "Jan", 342, 245;
        "Feb", 876, 654;
        "Mar", 512, 389;
        "Apr", 629, 521;
        "May", 458, 367;
        "Jun", 781, 598;
    }
}

fn config() -> ChartConfig {
    ChartConfig::new()
        .entry("desktop", ChartEntry::new("Desktop").color("var(--chart-1)"))
        .entry("mobile", ChartEntry::new("Mobile").color("var(--chart-2)"))
}

fn tooltip_title(month: String) -> impl IntoView {
    view! {
        <div class="border-border/50 mb-0.5 flex flex-col gap-0.5 border-b pb-2">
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
            <span class="text-foreground font-semibold">{amount}</span>
        </div>
    }
}

#[component]
pub fn CChart12() -> impl IntoView {
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>
                    "Inventory Levels"
                    <Badge variant=BadgeVariant::DestructiveLight class="ml-2">
                        <Icon icon=lucide::TRENDING_DOWN_ICON decorative=false attr:aria-hidden="true" />
                        "-3.2%"
                    </Badge>
                </CardTitle>
                <CardDescription>"Stock availability across warehouses"</CardDescription>
            </CardHeader>
            <CardContent>
                <ChartContainer config=config()>
                    <BarChart
                        data=data()
                        layout=ChartLayout::Vertical
                        margin=ChartMargin::new(0.0, 20.0, 0.0, -10.0)
                        bar_category_gap="30%"
                    >
                        <YAxis
                            axis_type=AxisType::Category
                            data_key="month"
                            tick_line=false
                            tick_margin=10
                            axis_line=false
                        />
                        <XAxis axis_type=AxisType::Number tick_line=false tick_margin=10 axis_line=false hide=true />
                        <ChartTooltip cursor=false>
                            <ChartTooltipContent
                                indicator=ChartIndicator::Dot
                                class="min-w-40 gap-2.5"
                                label_formatter=tooltip_title
                                formatter=tooltip_row
                            />
                        </ChartTooltip>
                        <Bar data_key="desktop" fill="var(--color-desktop)" radius=2 />
                        <Bar data_key="mobile" fill="var(--color-mobile)" radius=2 />
                    </BarChart>
                </ChartContainer>
            </CardContent>
        </Card>
    }
}
