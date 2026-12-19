use leptos::prelude::*;
use rustui::*;

fn price(date: Date) -> i64 {
    let seed = i64::from(date.year()) * 10_000 + i64::from(date.month()) * 100 + i64::from(date.day());
    50 + (seed * 9301 + 49_297) % 233_280 * 200 / 233_280
}

fn day(CalendarDay { date, outside }: CalendarDay) -> AnyView {
    let price = price(date);
    view! {
        {date.day()}
        {(!outside)
            .then(|| {
                view! {
                    <span class=(price < 100).then_some("text-green-600 dark:text-green-400")>"$" {price}</span>
                }
            })}
    }
    .into_any()
}

#[component]
pub fn CCalendar17() -> impl IntoView {
    let date = RwSignal::new(Some(Date::today()));
    view! {
        <Calendar
            selected=date
            show_outside_days=false
            class="rounded-lg border [--cell-size:--spacing(12)]"
            day_content=day
        />
    }
}
