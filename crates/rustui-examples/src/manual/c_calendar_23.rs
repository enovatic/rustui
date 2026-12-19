use leptos::prelude::*;
use rustui::date::locale;
use rustui::*;

#[component]
pub fn CCalendar23() -> impl IntoView {
    let language = RwSignal::new("en".to_string());
    let is_chinese = move || language.with(|language| language == "zh");
    let dates = RwSignal::new(Date::new(2026, 2, 9).map(|from| DateRange::new(from, from.add_days(8))));
    view! {
        <Card>
            <CardHeader class="flex items-center justify-between">
                <CardTitle>{move || if is_chinese() { "安排会议" } else { "Schedule a meeting" }}</CardTitle>
                <CardAction>
                    <Select value=language on_value_change=move |new| language.set(new)>
                        <SelectTrigger class="w-[60px]" attr:aria-label="Select language">
                            <SelectValue placeholder="Language" />
                        </SelectTrigger>
                        <SelectContent align=Align::Start align_item_with_trigger=false>
                            <SelectItem value="zh">"Chinese"</SelectItem>
                            <SelectItem value="en">"English"</SelectItem>
                        </SelectContent>
                    </Select>
                </CardAction>
            </CardHeader>
            <CardContent class="border-t pt-3">
                <Calendar
                    selected=dates
                    default_month=dates.get_untracked().map(|range| range.from)
                    locale=Signal::derive(move || if is_chinese() { &locale::ZH_CN } else { &locale::EN_US })
                    class="w-full bg-transparent p-0"
                />
            </CardContent>
        </Card>
    }
}
