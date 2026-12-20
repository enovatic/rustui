use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCalendar18() -> impl IntoView {
    let today = Date::today();
    let date = RwSignal::new(Date::new(today.year(), 2, 12));
    let month = RwSignal::new(today.start_of_month());
    let preset = move |(label, days): (&'static str, i64)| {
        view! {
            <Button
                variant=ButtonVariant::Outline
                size=ButtonSize::Sm
                class="flex-1"
                on:click=move |_| {
                    let new = Date::today().add_days(days);
                    date.set(Some(new));
                    month.set(new.start_of_month());
                }
            >
                {label}
            </Button>
        }
    };
    view! {
        <Card class="mx-auto w-fit max-w-[300px]" size=CardSize::Sm>
            <CardContent>
                <Calendar
                    selected=date
                    month=month
                    on_month_change=move |new| month.set(new)
                    fixed_weeks=true
                    class="p-0 [--cell-size:--spacing(9.5)]"
                />
            </CardContent>
            <CardFooter class="flex flex-wrap gap-2 border-t">
                {[("Today", 0), ("Tomorrow", 1), ("3 days", 3), ("Week", 7), ("2 weeks", 14)].map(preset).collect_view()}
            </CardFooter>
        </Card>
    }
}
