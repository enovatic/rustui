use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCalendar7() -> impl IntoView {
    let date = RwSignal::new(Some(Date::today()));
    let classes = CalendarClasses {
        month_caption: Some("ms-2.5 justify-start"),
        nav: Some("flex items-center w-full absolute -top-1 inset-x-0 justify-end"),
        ..Default::default()
    };
    view! {
        <Card class="p-0">
            <CardContent class="p-0">
                <Calendar selected=date classes=classes />
            </CardContent>
        </Card>
    }
}
