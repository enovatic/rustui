use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCalendar20() -> impl IntoView {
    let date = RwSignal::new(Some(Date::today()));
    view! {
        <Card class="p-0">
            <CardContent class="p-0">
                <Calendar selected=date number_of_months=2 />
            </CardContent>
        </Card>
    }
}
