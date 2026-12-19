use leptos::prelude::*;
use rustui::*;

fn data() -> Vec<ChartRow> {
    chart_rows! {
        skill, score;
        "Frontend", 92;
        "Backend", 78;
        "DevOps", 68;
        "Design", 74;
        "Testing", 85;
        "Security", 62;
    }
}

fn config() -> ChartConfig {
    ChartConfig::new().entry("score", ChartEntry::new("Proficiency").color("var(--chart-1)"))
}

#[component]
pub fn CChart23() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs">
            <CardHeader class="items-center pb-0">
                <CardTitle>"Skill Assessment"</CardTitle>
                <CardDescription>"Team proficiency across key areas"</CardDescription>
            </CardHeader>
            <CardContent class="flex-1 pb-0">
                <ChartContainer config=config() class="mx-auto aspect-square max-h-[280px]">
                    <RadarChart data=data()>
                        <defs>
                            <linearGradient id="chart24-fill" x1="0" y1="0" x2="0" y2="1">
                                <stop offset="0%" stop-color="var(--color-score)" stop-opacity="0.5" />
                                <stop offset="100%" stop-color="var(--color-score)" stop-opacity="0.08" />
                            </linearGradient>
                            <filter id="chart24-glow" x="-20%" y="-20%" width="140%" height="140%">
                                <feGaussianBlur stdDeviation="6" result="blur" />
                                <feComposite in="SourceGraphic" in2="blur" operator="over" />
                            </filter>
                        </defs>
                        <ChartTooltip>
                            <ChartTooltipContent />
                        </ChartTooltip>
                        <PolarAngleAxis data_key="skill" tick=ChartPaint::new().font_size(12) />
                        <PolarGrid stroke_dasharray="3 3" />
                        <Radar
                            data_key="score"
                            fill="url(#chart24-fill)"
                            stroke="var(--color-score)"
                            stroke_width=2
                            dot=ChartPaint::new().r(4).fill("var(--color-score)").stroke_width(0)
                            paint=ChartPaint::new().filter("url(#chart24-glow)")
                        />
                    </RadarChart>
                </ChartContainer>
            </CardContent>
        </Card>
    }
}
