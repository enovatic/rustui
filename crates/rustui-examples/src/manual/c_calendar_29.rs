use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[component]
pub fn CCalendar29() -> impl IntoView {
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
        <Popover>
            <PopoverTrigger>
                <Button
                    class="group/pick-date w-60 justify-between"
                    attr:id="c-calendar-29-field"
                    variant=ButtonVariant::Outline
                    // A button inside a button is split in two by the browser.
                    render=As::span()
                >
                    <span class="truncate text-muted-foreground">{move || {
                        let DateRange { from, to } = dates.get();
                        let day = |date: Date| date.format("LLL dd, y");
                        to.map_or_else(|| day(from), |to| format!("{} - {}", day(from), day(to)))
                    }}</span>
                    <Icon
                        icon=lucide::CALENDAR_ICON
                        class="text-muted-foreground/80 group-hover:text-foreground shrink-0 transition-colors"
                    />
                </Button>
            </PopoverTrigger>
            <PopoverContent align=Align::Start class="w-auto p-0">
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
            </PopoverContent>
        </Popover>
    }
}
