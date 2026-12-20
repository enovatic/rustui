use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

fn data() -> Vec<ChartRow> {
    chart_rows! {
        month, desktop;
        "January", 289;
        "February", 345;
        "March", 412;
        "April", 478;
        "May", 534;
        "June", 456;
        "July", 523;
        "August", 589;
        "September", 467;
        "October", 398;
        "November", 356;
        "December", 423;
    }
}

fn config() -> ChartConfig {
    ChartConfig::new().entry("desktop", ChartEntry::new("Desktop").color("var(--chart-4)"))
}

const THIN: f64 = 6.0;

/// Barre fine qui s'élargit sous la souris et montre sa valeur.
#[component]
fn CustomBar(bar: BarShape, active_index: RwSignal<Option<usize>>) -> impl IntoView {
    let BarShape { x, y, width, height, fill, index, row, .. } = bar;
    let is_active = Memo::new(move |_| active_index.get() == Some(index));
    let open = chart_motion(
        0.0,
        move || if is_active.get() { 1.0 } else { 0.0 },
        move || ChartMotion::Spring(if is_active.get() { 0.5 } else { 1.0 }),
    );
    let bar_width = move || THIN + (width - THIN) * open.get();
    let bar_x = move || x + (width - THIN) / 2.0 * (1.0 - open.get());
    let origin = "transform-origin:50% 50%;transform-box:fill-box";
    let text_fill = fill.clone();
    let value = move || {
        let shown = chart_motion(0.0, || 1.0, || ChartMotion::EaseInOut(0.1));
        let hidden = move || 1.0 - shown.get();
        view! {
            <text
                class="font-mono"
                x=x + width / 2.0
                y=y - 5.0
                text-anchor="middle"
                fill=text_fill.clone()
                opacity=move || shown.get()
                filter=move || format!("blur({}px)", 3.0 * hidden())
                style=move || {
                    format!(
                        "will-change:transform, opacity;transform:translateY({}px);{origin};opacity:{};filter:blur({}px)",
                        10.0 * (shown.get() - 1.0), shown.get(), 3.0 * hidden(),
                    )
                }
            >
                {row.get("desktop").to_string()}
            </text>
        }
    };
    view! {
        <g on:mouseenter=move |_| active_index.set(Some(index))>
            <rect
                y=y
                height=height
                fill=fill
                rx="3"
                width=move || format!("{}px", bar_width())
                style=move || format!("will-change:transform, width;transform:translateX({}px);{origin}", bar_x())
            />
            <Show when=move || is_active.get()>{value.clone()}</Show>
        </g>
    }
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
pub fn CChart11() -> impl IntoView {
    let active_index = RwSignal::new(None::<usize>);
    let shown_value = move || active_index.get().map_or(123.into(), |index| data()[index].get("desktop"));

    view! {
        <Card class="w-full max-w-md">
            <CardHeader>
                <CardTitle class="flex items-center gap-2">
                    "Conversion Rates"
                    <span class="ml-auto font-mono text-xl tracking-tighter">
                        "$"
                        {move || shown_value().to_string()}
                    </span>
                    <Badge variant=BadgeVariant::SuccessLight>
                        <Icon icon=lucide::TRENDING_UP_ICON decorative=false attr:aria-hidden="true" />
                        <span>"5.2%"</span>
                    </Badge>
                </CardTitle>
                <CardDescription>"Real-time funnel conversion tracking"</CardDescription>
            </CardHeader>
            <CardContent>
                <ChartContainer config=config()>
                    <BarChart
                        data=data()
                        on_mouse_leave=move |_| active_index.set(None)
                        margin=ChartMargin::new(20.0, 12.0, 12.0, 12.0)
                    >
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
                        <Bar
                            data_key="desktop"
                            fill="var(--color-desktop)"
                            shape=move |bar| view! { <CustomBar bar active_index /> }
                        />
                    </BarChart>
                </ChartContainer>
            </CardContent>
        </Card>
    }
}
