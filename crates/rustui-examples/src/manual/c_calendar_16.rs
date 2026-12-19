use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCalendar16() -> impl IntoView {
    let today = Date::today();
    let last_7_days = DateRange::new(today.add_days(-6), today);
    let month = RwSignal::new(today);
    let dates = RwSignal::new(last_7_days);
    let selected = CalendarSelection::range(Signal::derive(move || Some(dates.get())), move |new| {
        if let Some(new) = new {
            dates.set(new);
        }
    });
    let (last_month, last_year) = (today.add_months(-1), today.add_years(-1));
    let presets = [
        ("Today", DateRange::new(today, today)),
        ("Yesterday", DateRange::new(today.add_days(-1), today.add_days(-1))),
        ("Last 7 days", last_7_days),
        ("Last 30 days", DateRange::new(today.add_days(-29), today)),
        ("Month to date", DateRange::new(today.start_of_month(), today)),
        ("Last month", DateRange::new(last_month.start_of_month(), last_month.end_of_month())),
        ("Year to date", DateRange::new(today.start_of_year(), today)),
        ("Last year", DateRange::new(last_year.start_of_year(), last_year.end_of_year())),
    ];
    let preset = move |(label, range): (&'static str, DateRange)| {
        view! {
            <Button
                class="w-full justify-start"
                on:click=move |_| {
                    dates.set(range);
                    month.set(range.to.unwrap_or(range.from));
                }
                size=ButtonSize::Sm
                variant=ButtonVariant::Ghost
            >
                {label}
            </Button>
        }
    };
    view! {
        <Card class="p-0">
            <CardContent class="p-0">
                <div class="flex max-sm:flex-col">
                    <div class="relative py-4 max-sm:order-1 max-sm:border-t sm:w-32">
                        <div class="h-full sm:border-e">
                            <div class="flex flex-col px-2">{presets.map(preset).collect_view()}</div>
                        </div>
                    </div>
                    <Calendar
                        selected=selected
                        disabled=vec![DateMatcher::After(today)]
                        month=month
                        on_month_change=move |new| month.set(new)
                    />
                </div>
            </CardContent>
        </Card>
    }
}
