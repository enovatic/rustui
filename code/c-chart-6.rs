use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

fn data() -> Vec<ChartRow> {
    chart_rows! {
        month, desktop;
        "Jan", 340;
        "Feb", 600;
        "Mar", 510;
        "Apr", 620;
        "May", 450;
        "Jun", 780;
        "Jul", 390;
        "Aug", 920;
        "Sep", 640;
        "Oct", 530;
        "Nov", 800;
        "Dec", 270;
    }
}

fn config() -> ChartConfig {
    ChartConfig::new().entry("desktop", ChartEntry::new("Desktop").color("var(--chart-1)"))
}

fn bar_3d(bar: BarShape) -> impl IntoView {
    let BarShape { x, y, width, height, .. } = bar;
    // Profondeur de la perspective, 15 pixels au plus.
    let depth = (width * 0.3).min(15.0);
    let side = [
        (x + width + 3.0, y - 3.0),
        (x + width + depth - 3.0, y - depth + 3.0),
        (x + width + depth - 3.0, y + height - depth - 3.0),
        (x + width + 3.0, y + height - 3.0),
    ];
    let top = [
        (x + 3.0, y - 3.0),
        (x + width - 3.0, y - 3.0),
        (x + width + depth - 3.0, y - depth + 3.0),
        (x + depth + 3.0, y - depth + 3.0),
    ];
    let points = |corners: [(f64, f64); 4]| corners.map(|(x, y)| format!("{x},{y}")).join(" ");
    view! {
        <g>
            // Face arrière
            <rect x=x + depth y=y - depth width=width height=height fill="url(#bar-gradient-back)" rx="3" />
            // Côté droit
            <polygon points=points(side) fill="url(#bar-gradient-side)" />
            // Dessus
            <polygon points=points(top) fill="url(#bar-gradient-top)" />
            // Face avant
            <rect x=x y=y width=width height=height fill="url(#bar-gradient-front)" rx="3" />
        </g>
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
                <div class="bg-chart-1 h-2.5 w-2.5 shrink-0 rounded-xs" />
                <span class="text-muted-foreground">{label}</span>
            </div>
            <span class="text-foreground font-semibold">{amount}</span>
        </div>
    }
}

#[component]
pub fn CChart6() -> impl IntoView {
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>
                    "Regional Performance"
                    <Badge variant=BadgeVariant::SuccessLight class="ml-2">
                        <Icon icon=lucide::TRENDING_UP_ICON decorative=false attr:aria-hidden="true" />
                        "+15.7%"
                    </Badge>
                </CardTitle>
                <CardDescription>"Global sales distribution by region"</CardDescription>
            </CardHeader>
            <CardContent>
                <ChartContainer config=config()>
                    <BarChart data=data() margin=ChartMargin::new(40.0, 40.0, 20.0, 20.0) bar_category_gap="20%">
                        <defs>
                            <linearGradient id="bar-gradient-front" x1="0" y1="0" x2="0" y2="1">
                                <stop offset="0%" stop-color="var(--chart-1)" stop-opacity="0.9" />
                                <stop offset="100%" stop-color="var(--chart-1)" stop-opacity="0.7" />
                            </linearGradient>
                            <linearGradient id="bar-gradient-back" x1="0" y1="0" x2="0" y2="1">
                                <stop offset="0%" stop-color="var(--chart-1)" stop-opacity="0.5" />
                                <stop offset="100%" stop-color="var(--chart-1)" stop-opacity="0.3" />
                            </linearGradient>
                            <linearGradient id="bar-gradient-side" x1="0" y1="0" x2="1" y2="0">
                                <stop offset="0%" stop-color="var(--chart-1)" stop-opacity="0.6" />
                                <stop offset="100%" stop-color="var(--chart-1)" stop-opacity="0.4" />
                            </linearGradient>
                            <linearGradient id="bar-gradient-top" x1="0" y1="0" x2="1" y2="1">
                                <stop offset="0%" stop-color="var(--chart-1)" stop-opacity="0.7" />
                                <stop offset="100%" stop-color="var(--chart-1)" stop-opacity="0.5" />
                            </linearGradient>
                        </defs>
                        <XAxis data_key="month" tick_line=false axis_line=false tick_margin=12 />
                        <ChartTooltip cursor=false>
                            <ChartTooltipContent
                                indicator=ChartIndicator::Dot
                                class="min-w-40 gap-2.5"
                                label_formatter=tooltip_title
                                formatter=tooltip_row
                            />
                        </ChartTooltip>
                        <Bar data_key="desktop" fill="url(#bar-gradient-front)" shape=bar_3d />
                    </BarChart>
                </ChartContainer>
            </CardContent>
        </Card>
    }
}
