use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCalendar5() -> impl IntoView {
    let date = RwSignal::new(Some(Date::today()));
    let classes = CalendarClasses { day_button: Some("!rounded-full"), ..Default::default() };
    view! {
        <Card class="p-0">
            <CardContent class="p-0">
                <Calendar selected=date classes=classes />
            </CardContent>
        </Card>
    }
}
