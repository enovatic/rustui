use leptos::prelude::*;
use rustui::*;

fn week_number(week: CalendarWeekNumber) -> AnyView {
    view! {
        <th class=week.class aria-label=week.label scope="row" role="rowheader">
            <span class="text-muted-foreground inline-flex size-8 items-center justify-center text-sm font-normal">
                {week.number}
            </span>
        </th>
    }
    .into_any()
}

#[component]
pub fn CCalendar10() -> impl IntoView {
    let date = RwSignal::new(Some(Date::today()));
    view! {
        <Card class="p-0">
            <CardContent class="p-0">
                <Calendar selected=date fixed_weeks=true show_week_number=true week_number=week_number />
            </CardContent>
        </Card>
    }
}
