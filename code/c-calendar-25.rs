use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[component]
pub fn CCalendar25() -> impl IntoView {
    let dates = RwSignal::new(None::<DateRange>);
    let day = |date: Date| date.format("LLL dd, y");
    let label = move || match dates.get() {
        None => "Pick a date range".into_any(),
        Some(DateRange { from, to: None }) => day(from).into_any(),
        Some(DateRange { from, to: Some(to) }) => view! { {day(from)} " -" {" "} {day(to)} }.into_any(),
    };
    view! {
        <Popover>
            <PopoverTrigger>
                <Button
                    class="group/pick-date w-60 justify-between"
                    attr:id="c-calendar-25-field"
                    variant=ButtonVariant::Outline
                    // A button inside a button is split in two by the browser.
                    render=As::span()
                >
                    <span class=move || {
                        if dates.get().is_none() { "truncate text-muted-foreground" } else { "truncate" }
                    }>{label}</span>
                    <Icon
                        icon=lucide::CALENDAR_ICON
                        class="text-muted-foreground/80 group-hover:text-foreground shrink-0 transition-colors"
                    />
                </Button>
            </PopoverTrigger>
            <PopoverContent align=Align::Start class="w-auto p-0">
                <Card class="p-0">
                    <CardContent class="p-0">
                        <Calendar selected=dates number_of_months=2 />
                    </CardContent>
                </Card>
            </PopoverContent>
        </Popover>
    }
}
