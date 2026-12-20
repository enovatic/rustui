use leptos::prelude::*;
use rustui::*;

/// The range cannot cross midnight: the start stops at 23:30, so the shortest meeting still ends by 23:45, the last 15-minute
/// slot of the day.
const STEP: i32 = 15;
const LATEST_END: i32 = 23 * 60 + 45;

/// Minutes since midnight, both ways, through the picker's own value format.
fn to_minutes(value: &str) -> i32 {
    parse_time_value(value).map_or(0, |time| (time.hour * 60 + time.minute) as i32)
}

fn from_minutes(minutes: i32) -> String {
    let time = TimePickerTime::new((minutes / 60) as u32, (minutes % 60) as u32, 0);
    format_time_value(&time, TimePickerGranularity::Minute)
}

fn format_duration(minutes: i32) -> String {
    match (minutes / 60, minutes % 60) {
        (0, rest) => format!("{rest} min"),
        (hours, 0) => format!("{hours} h"),
        (hours, rest) => format!("{hours} h {rest} min"),
    }
}

#[component]
pub fn CTimePicker8() -> impl IntoView {
    let start = RwSignal::new(Some("09:00".to_string()));
    let end = RwSignal::new(Some("10:00".to_string()));
    let change_start = move |next: Option<String>| {
        let before = start.get_untracked();
        start.set(next.clone());
        let (Some(next), Some(until)) = (next, end.get_untracked()) else { return };
        // The end moves by the same amount, so the meeting keeps its length. After a Clear there is no old start to shift
        // from, so the end is only pushed past the new start when it would otherwise sit before it.
        let shift = before.map_or(0, |before| to_minutes(&next) - to_minutes(&before));
        let shifted = (to_minutes(&until) + shift).max(to_minutes(&next) + STEP);
        end.set(Some(from_minutes(shifted.min(LATEST_END))));
    };
    let earliest_end = Signal::derive(move || start.get().map(|start| from_minutes(to_minutes(&start) + STEP)));
    let status = move || match (start.get(), end.get()) {
        (Some(start), Some(end)) => {
            format!("Duration: {}", format_duration(to_minutes(&end) - to_minutes(&start)))
        }
        _ => "Pick a start and an end time".to_string(),
    };
    view! {
        <div class="flex w-full max-w-sm flex-col gap-3">
            <FieldGroup class="grid grid-cols-2">
                <Field>
                    <FieldLabel attr:id="c-time-picker-8-start-label" html_for="c-time-picker-8-start">
                        "Start"
                    </FieldLabel>
                    <TimePicker
                        id="c-time-picker-8-start"
                        minute_step=STEP as u32
                        max="23:30"
                        value=start
                        on_value_change=change_start
                        labelled_by="c-time-picker-8-start-label"
                    />
                </Field>
                <Field>
                    <FieldLabel attr:id="c-time-picker-8-end-label" html_for="c-time-picker-8-end">
                        "End"
                    </FieldLabel>
                    // A `min` that follows the start disables every earlier slot, so the duration can never reach zero or go
                    // negative.
                    <TimePicker
                        id="c-time-picker-8-end"
                        minute_step=STEP as u32
                        min=earliest_end
                        value=end
                        on_value_change=move |next| end.set(next)
                        labelled_by="c-time-picker-8-end-label"
                    />
                </Field>
            </FieldGroup>
            <p role="status" class="text-muted-foreground text-sm">
                {status}
            </p>
        </div>
    }
}
