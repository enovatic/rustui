use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCalendar12() -> impl IntoView {
    let today = Date::today();
    let selected = today.add_days(-28);
    let month = RwSignal::new(selected);
    let date = RwSignal::new(Some(selected));
    view! {
        <Card class="p-0">
            <CardContent class="p-0">
                <Calendar selected=date month=month on_month_change=move |new| month.set(new) />
                <Button
                    class="mb-2 ml-4"
                    size=ButtonSize::Sm
                    variant=ButtonVariant::Outline
                    on:click=move |_| {
                        date.set(Some(today));
                        month.set(today);
                    }
                >
                    "Current today"
                </Button>
            </CardContent>
        </Card>
    }
}
