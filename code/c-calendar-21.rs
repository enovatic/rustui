use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCalendar21() -> impl IntoView {
    let first = Date::today().start_of_month();
    let dates = RwSignal::new(Some(DateRange::new(first.add_days(5), first.add_days(17))));
    view! {
        <Card class="p-0">
            <CardContent class="p-0">
                <Calendar selected=dates number_of_months=2 />
            </CardContent>
        </Card>
    }
}
