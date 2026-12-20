use leptos::prelude::*;
use rustui::*;

const WEEKDAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

#[component]
pub fn CTimePicker13() -> impl IntoView {
    // Fixed dates, so the server and every visitor render the same month.
    let date = RwSignal::new(Date::new(2026, 10, 14));
    let time = RwSignal::new(Some("09:00".to_string()));
    let scheduled = RwSignal::new(None::<String>);
    let summary = Memo::new(move |_| {
        let day = date.get()?;
        let (weekday, month) = (WEEKDAYS[day.weekday() as usize], MONTHS[day.month() as usize - 1]);
        Some(format!("{weekday}, {month} {} at {}", day.day(), time.get()?))
    });
    // Derived, so changing the day or the time after scheduling reads as a new, unsaved choice again.
    let is_scheduled = move || scheduled.get() == summary.get();
    let change_time = move |next: Option<String>| {
        // No footer means no Clear, so `next` is never empty here.
        if next.is_some() {
            time.set(next);
        }
    };
    view! {
        <Card class="mx-auto w-fit max-w-full">
            <CardHeader>
                <CardTitle>"Schedule a post"</CardTitle>
                <CardDescription>"Pick the day and the time it goes live."</CardDescription>
            </CardHeader>
            <CardContent>
                <div class="flex flex-col items-center gap-4 sm:flex-row sm:items-start">
                    // `required` keeps one day selected, so the summary always has a date to show.
                    <Calendar selected=date required=true default_month=Date::new(2026, 10, 1) />
                    <div class="flex justify-center self-stretch max-sm:border-t max-sm:pt-4 sm:border-s sm:ps-4">
                        <TimePicker label="Publish time" value=time on_value_change=change_time minute_step=15>
                            <TimePickerPanel class="[--time-picker-rows:7]">
                                // No footer: Now would set the time but not the date.
                                <TimePickerColumns />
                            </TimePickerPanel>
                        </TimePicker>
                    </div>
                </div>
            </CardContent>
            <CardFooter>
                <p role="status" class="me-3 min-w-0 flex-1 text-sm">
                    {move || {
                        is_scheduled()
                            .then(|| view! { <span class="text-muted-foreground">"Scheduled for "</span> })
                    }}
                    <span class="font-medium tabular-nums">{summary}</span>
                </p>
                <Button on:click=move |_| scheduled.set(summary.get_untracked())>"Schedule"</Button>
            </CardFooter>
        </Card>
    }
}
