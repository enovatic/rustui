use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

fn data() -> Vec<ChartRow> {
    chart_rows! {
        month, desktop;
        "Jan", 120;
        "Feb", 250;
        "Mar", 200;
        "Apr", 170;
        "May", 209;
        "Jun", 210;
        "Jul", 150;
        "Aug", 230;
        "Sep", 180;
        "Oct", 190;
        "Nov", 200;
        "Dec", 120;
    }
}

fn config() -> ChartConfig {
    ChartConfig::new().entry("desktop", ChartEntry::new("Desktop").color("var(--chart-3)"))
}

fn gradient_bar(bar: BarShape) -> impl IntoView {
    let BarShape { x, y, width, height, fill, data_key, .. } = bar;
    let id = format!("gradient-bar-pattern-{data_key}");
    let url = format!("url(#{id})");
    view! {
        <defs>
            <linearGradient id=id.clone() x1="0" y1="0" x2="0" y2="1">
                <stop offset="0%" stop-color=fill.clone() stop-opacity="0.7" />
                <stop offset="50%" stop-color=fill.clone() stop-opacity="0.4" />
                <stop offset="100%" stop-color=fill stop-opacity="0.2" />
            </linearGradient>
        </defs>
        <rect x=x y=y width=width height=height stroke="none" fill=url rx="6" ry="6" />
    }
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
pub fn CChart7() -> impl IntoView {
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>
                    "Engagement Metrics"
                    <Badge variant=BadgeVariant::SuccessLight class="ml-2">
                        <Icon icon=lucide::TRENDING_UP_ICON decorative=false attr:aria-hidden="true" />
                        "+2.4%"
                    </Badge>
                </CardTitle>
                <CardDescription>"User interaction and click-through rates"</CardDescription>
            </CardHeader>
            <CardContent>
                <ChartContainer config=config()>
                    <BarChart data=data() margin=ChartMargin::new(20.0, 12.0, 12.0, 12.0) bar_category_gap="15%">
                        <XAxis data_key="month" tick_line=false axis_line=false tick_margin=8 />
                        <ChartTooltip cursor=false>
                            <ChartTooltipContent
                                indicator=ChartIndicator::Dot
                                class="min-w-40 gap-2.5"
                                label_formatter=tooltip_title
                                formatter=tooltip_row
                            />
                        </ChartTooltip>
                        <Bar data_key="desktop" fill="var(--color-desktop)" shape=gradient_bar />
                    </BarChart>
                </ChartContainer>
            </CardContent>
        </Card>
    }
}
