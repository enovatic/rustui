use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCalendar6() -> impl IntoView {
    let today = Date::today();
    let dates = RwSignal::new(Some(DateRange::new(today, today.add_days(5))));
    let classes = CalendarClasses {
        day: Some(
            "relative before:absolute before:inset-y-px before:inset-x-0 [&.range-start:not(.range-end):before]:bg-linear-to-r before:from-transparent before:from-50% before:to-accent before:to-50% [&.range-end:not(.range-start):before]:bg-linear-to-l",
        ),
        day_button: Some(
            "!rounded-full group-[.range-start:not(.range-end)]:rounded-e-full group-[.range-end:not(.range-start)]:rounded-s-full",
        ),
        ..Default::default()
    };
    view! {
        <Card class="p-0">
            <CardContent class="p-0">
                <Calendar selected=dates classes=classes />
            </CardContent>
        </Card>
    }
}
