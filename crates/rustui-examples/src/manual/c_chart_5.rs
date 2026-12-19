use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

fn data() -> Vec<ChartRow> {
    chart_rows! {
        month, desktop, mobile;
        "Jan", 340, 180;
        "Feb", 870, 420;
        "Mar", 510, 280;
        "Apr", 620, 350;
        "May", 450, 240;
        "Jun", 780, 390;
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
pub fn CChart5() -> impl IntoView {
    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle>
                    "User Acquisition"
                    <Badge variant=BadgeVariant::DestructiveLight class="ml-2">
                        <Icon icon=lucide::TRENDING_DOWN_ICON decorative=false attr:aria-hidden="true" />
                        "-15%"
                    </Badge>
                </CardTitle>
                <CardDescription>"Quarterly user growth tracking"</CardDescription>
            </CardHeader>
            <CardContent>
                <ChartContainer config=config()>
                    <BarChart data=data() margin=ChartMargin::new(20.0, 12.0, 12.0, 12.0)>
                        <defs>
                            <pattern
                                id="chart3-diagonal-stripe-pattern"
                                patternUnits="userSpaceOnUse"
                                width="8"
                                height="8"
                            >
                                <rect width="8" height="8" fill="var(--color-desktop)" opacity="0.1" />
                                <path
                                    d="M0,8 L8,0 M4,12 L12,4 M-4,4 L4,-4"
                                    stroke="var(--color-desktop)"
                                    stroke-width="1.5"
                                    opacity="0.6"
                                />
                                <path
                                    d="M2,10 L10,2 M6,14 L14,6 M-2,6 L6,-2"
                                    stroke="var(--color-desktop)"
                                    stroke-width="1"
                                    opacity="0.3"
                                />
                            </pattern>
                            <linearGradient id="bar-gradient" x1="0" y1="0" x2="0" y2="1">
                                <stop offset="0%" stop-color="var(--chart-1)" stop-opacity="0.9" />
                                <stop offset="100%" stop-color="var(--chart-1)" stop-opacity="0.6" />
                            </linearGradient>
                        </defs>
                        <XAxis data_key="month" tick_line=false axis_line=false tick_margin=8 />
                        <ChartTooltip cursor=false>
                            <ChartTooltipContent
                                indicator=ChartIndicator::Dot
                                class="min-w-40 gap-2.5"
                                label_formatter=tooltip_title
                                formatter=tooltip_row
                            />
                        </ChartTooltip>
                        <Bar
                            data_key="desktop"
                            fill="url(#chart3-diagonal-stripe-pattern)"
                            stroke="var(--color-desktop)"
                            stroke_width=1
                            radius=[4, 4, 4, 4]
                        />
                        <Bar
                            data_key="mobile"
                            fill="var(--color-mobile)"
                            stroke="var(--color-mobile)"
                            stroke_width=1
                            radius=[4, 4, 4, 4]
                        />
                    </BarChart>
                </ChartContainer>
            </CardContent>
        </Card>
    }
}
