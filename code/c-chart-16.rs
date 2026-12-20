use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

fn data() -> Vec<ChartRow> {
    chart_rows! {
        week, signups;
        "W1", 64;
        "W2", 78;
        "W3", 52;
        "W4", 92;
        "W5", 85;
        "W6", 110;
        "W7", 98;
        "W8", 125;
    }
}

fn config() -> ChartConfig {
    ChartConfig::new().entry("signups", ChartEntry::new("Signups").color("var(--chart-3)"))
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
pub fn CChart16() -> impl IntoView {
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>
                    "New Signups"
                    <Badge variant=BadgeVariant::SuccessLight class="ml-2">
                        <Icon icon=lucide::TRENDING_UP_ICON decorative=false attr:aria-hidden="true" />
                        "+144%"
                    </Badge>
                </CardTitle>
                <CardDescription>"Weekly user registration trends"</CardDescription>
            </CardHeader>
            <CardContent>
                <ChartContainer config=config()>
                    <AreaChart data=data() margin=ChartMargin::new(20.0, 2.0, 0.0, 2.0)>
                        <defs>
                            <linearGradient id="chart16-fill" x1="0" y1="0" x2="0" y2="1">
                                <stop offset="5%" stop-color="var(--color-signups)" stop-opacity="0.35" />
                                <stop offset="95%" stop-color="var(--color-signups)" stop-opacity="0" />
                            </linearGradient>
                            <filter id="chart16-dot-glow" x="-50%" y="-50%" width="200%" height="200%">
                                <feGaussianBlur stdDeviation="3" result="blur" />
                                <feComposite in="SourceGraphic" in2="blur" operator="over" />
                            </filter>
                            <filter id="chart16-line-glow" x="-10%" y="-20%" width="120%" height="140%">
                                <feGaussianBlur stdDeviation="8" result="blur" />
                                <feComposite in="SourceGraphic" in2="blur" operator="over" />
                            </filter>
                        </defs>
                        <CartesianGrid vertical=false stroke_dasharray="3 3" />
                        <XAxis data_key="week" tick_line=false axis_line=false tick_margin=8 />
                        <ChartTooltip cursor=false>
                            <ChartTooltipContent
                                indicator=ChartIndicator::Dot
                                class="min-w-36 gap-2.5"
                                formatter=tooltip_row
                            />
                        </ChartTooltip>
                        <Area
                            data_key="signups"
                            curve=CurveType::Natural
                            fill="url(#chart16-fill)"
                            stroke="var(--color-signups)"
                            stroke_width=2
                            dot=ChartPaint::new().r(4).fill("var(--color-signups)").stroke_width(2).stroke("var(--background)").filter("url(#chart16-dot-glow)")
                            active_dot=ChartPaint::new().r(6).stroke_width(3).stroke("var(--background)")
                            paint=ChartPaint::new().filter("url(#chart16-line-glow)")
                        />
                    </AreaChart>
                </ChartContainer>
            </CardContent>
        </Card>
    }
}
