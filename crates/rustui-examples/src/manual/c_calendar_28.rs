use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[component]
pub fn CCalendar28() -> impl IntoView {
    let today = Date::today();
    let month = RwSignal::new(today);
    let date = RwSignal::new(today);
    let selected = CalendarSelection::single(Signal::derive(move || Some(date.get())), move |new| {
        if let Some(new) = new {
            date.set(new);
        }
    });
    let presets = [
        ("Today", today),
        ("Yesterday", today.add_days(-1)),
        ("Last week", today.add_days(-7)),
        ("Last month", today.add_months(-1)),
        ("Last year", today.add_years(-1)),
    ];
    let preset = move |(label, day): (&'static str, Date)| {
        view! {
            <Button
                class="w-full justify-start"
                on:click=move |_| {
                    date.set(day);
                    month.set(day);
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
                    attr:id="c-calendar-28-field"
                    variant=ButtonVariant::Outline
                    // A button inside a button is split in two by the browser.
                    render=As::span()
                >
                    <span class="truncate text-muted-foreground">{move || date.get().format("LLL dd, y")}</span>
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
