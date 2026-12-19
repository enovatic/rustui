use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCalendar4() -> impl IntoView {
    let today = Date::today();
    let dates = RwSignal::new([-17, 2, 6, 8].map(|days| today.add_days(days)).to_vec());
    view! {
        <Card class="p-0">
            <CardContent class="p-0">
                <Calendar selected=dates />
            </CardContent>
        </Card>
    }
}
