use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

fn data() -> Vec<ChartRow> {
    chart_rows! {
        month, desktop;
        "Jan", 300;
        "Feb", 600;
        "Mar", 500;
        "Apr", 600;
        "May", 400;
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

fn duotone_bar(bar: BarShape) -> impl IntoView {
    let BarShape { x, y, width, height, fill, data_key, .. } = bar;
    let id = format!("duotone-bar-pattern-{data_key}");
    let url = format!("url(#{id})");
    view! {
        <rect rx="4" x=x y=y width=width height=height stroke="none" fill=url />
        <defs>
            <linearGradient id=id.clone() x1="0" y1="0" x2="1" y2="0">
                <stop offset="50%" stop-color=fill.clone() stop-opacity="0.4" />
                <stop offset="50%" stop-color=fill />
            </linearGradient>
        </defs>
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
pub fn CChart10() -> impl IntoView {
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>
                    "Operational Efficiency"
                    <Badge variant=BadgeVariant::SuccessLight class="ml-2">
                        <Icon icon=lucide::TRENDING_UP_ICON decorative=false attr:aria-hidden="true" />
                        "+12.5%"
                    </Badge>
                </CardTitle>
                <CardDescription>"Supply chain performance metrics"</CardDescription>
            </CardHeader>
            <CardContent>
                <ChartContainer config=config()>
                    <BarChart data=data() margin=ChartMargin::new(20.0, 12.0, 12.0, 12.0)>
                        <XAxis data_key="month" tick_line=false axis_line=false tick_margin=8 />
                        <ChartTooltip cursor=false>
                            <ChartTooltipContent
                                indicator=ChartIndicator::Dot
                                class="min-w-40 gap-2.5"
                                label_formatter=tooltip_title
                                formatter=tooltip_row
                            />
                        </ChartTooltip>
                        <Bar data_key="desktop" fill="var(--color-desktop)" shape=duotone_bar radius=4 />
                    </BarChart>
                </ChartContainer>
            </CardContent>
        </Card>
    }
}
