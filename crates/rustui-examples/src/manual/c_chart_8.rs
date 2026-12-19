use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

fn data() -> Vec<ChartRow> {
    chart_rows! {
        month, desktop;
        "Jan", 340;
        "Feb", 870;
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
    ChartConfig::new().entry("desktop", ChartEntry::new("Desktop").color("var(--chart-5)"))
}

fn bar_3d(bar: BarShape) -> impl IntoView {
    let BarShape { x, y, width, height, fill, .. } = bar;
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
            <rect x=x + depth y=y - depth width=width height=height fill=fill.clone() opacity="0.6" rx="3" />
            // Côté droit
            <polygon points=points(side) fill=fill.clone() opacity="0.7" />
            // Dessus
            <polygon points=points(top) fill=fill.clone() opacity="0.8" />
            // Face avant
            <rect x=x y=y width=width height=height fill=fill rx="3" />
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
                <div class="h-2.5 w-2.5 shrink-0 rounded-xs bg-(--color-bg)" style=format!("--color-bg:var(--color-{})", item.name) />
                <span class="text-muted-foreground">{label}</span>
            </div>
            <span class="text-foreground font-semibold">{amount}</span>
        </div>
    }
}

#[component]
pub fn CChart8() -> impl IntoView {
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>
                    "Financial Forecast"
                    <Badge variant=BadgeVariant::DestructiveLight class="ml-2">
                        <Icon icon=lucide::TRENDING_DOWN_ICON decorative=false attr:aria-hidden="true" />
                        "+8.2%"
                    </Badge>
                </CardTitle>
                <CardDescription>"Projected vs actual revenue growth"</CardDescription>
            </CardHeader>
            <CardContent>
                <ChartContainer config=config()>
                    <BarChart data=data() margin=ChartMargin::new(40.0, 40.0, 20.0, 20.0) bar_category_gap="20%">
                        <XAxis data_key="month" tick_line=false axis_line=false tick_margin=12 />
                        <ChartTooltip cursor=false>
                            <ChartTooltipContent
                                indicator=ChartIndicator::Dot
                                class="min-w-40 gap-2.5"
                                label_formatter=tooltip_title
                                formatter=tooltip_row
                            />
                        </ChartTooltip>
                        <Bar data_key="desktop" fill="var(--color-desktop)" shape=bar_3d />
                    </BarChart>
                </ChartContainer>
            </CardContent>
        </Card>
    }
}
