use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCalendar3() -> impl IntoView {
    let today = Date::today();
    let dates = RwSignal::new(None::<DateRange>);
    let disabled = vec![
        DateMatcher::Before(today),
        today.into(),
        DateMatcher::Weekdays(vec![0, 6]),
        DateRange::new(today.add_days(14), today.add_days(16)).into(),
        DateRange::new(today.add_days(23), today.add_days(24)).into(),
    ];
    view! {
        <Card class="p-0">
            <CardContent class="p-0">
                <Calendar selected=dates disabled=disabled exclude_disabled=true />
            </CardContent>
        </Card>
    }
}
