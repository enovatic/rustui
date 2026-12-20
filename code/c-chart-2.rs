use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

fn data() -> Vec<ChartRow> {
    chart_rows! {
        month, desktop, mobile;
        "January", 120, 80;
        "February", 250, 200;
        "March", 230, 120;
        "April", 70, 190;
        "May", 209, 130;
        "June", 210, 140;
    }
}

fn config() -> ChartConfig {
    ChartConfig::new()
        .entry("desktop", ChartEntry::new("Desktop").color("var(--chart-1)"))
        .entry("mobile", ChartEntry::new("Mobile").color("var(--chart-2)"))
}

fn short_month(month: ChartValue) -> String {
    month.to_string().chars().take(3).collect()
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
pub fn CChart2() -> impl IntoView {
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>
                    "Market Share"
                    <Badge variant=BadgeVariant::WarningLight class="ml-2">
                        <Icon icon=lucide::TRENDING_UP_ICON decorative=false attr:aria-hidden="true" />
                        "+12%"
                    </Badge>
                </CardTitle>
                <CardDescription>"Departmental performance comparison"</CardDescription>
            </CardHeader>
            <CardContent>
                <ChartContainer config=config()>
                    <BarChart data=data()>
                        <CartesianGrid vertical=false />
                        <XAxis
                            data_key="month"
                            tick_line=false
                            tick_margin=10
                            axis_line=false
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
                        <Bar data_key="desktop" fill="var(--color-desktop)" radius=4 />
                        <Bar data_key="mobile" fill="var(--color-mobile)" radius=4 />
                    </BarChart>
                </ChartContainer>
            </CardContent>
        </Card>
    }
}
