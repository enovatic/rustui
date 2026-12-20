use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCalendar2() -> impl IntoView {
    let today = Date::today();
    let dates = RwSignal::new(Some(DateRange::new(today, today.add_days(5))));
    view! {
        <Card class="p-0">
            <CardContent class="p-0">
                <Calendar selected=dates />
            </CardContent>
        </Card>
    }
}
