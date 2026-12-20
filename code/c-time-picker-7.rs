use leptos::prelude::*;
use rustui::*;

const BOOKED: [&str; 3] = ["10:00", "14:30", "15:00"];

/// Values arrive as `HH:mm`, so plain string comparison orders them.
fn is_unavailable((value, _): (String, TimePickerTime)) -> bool {
    ("12:00".."13:00").contains(&value.as_str()) || BOOKED.contains(&value.as_str())
}

#[component]
pub fn CTimePicker7() -> impl IntoView {
    view! {
        <div class="w-full max-w-xs">
            <Field>
                <FieldLabel attr:id="appointment-time-label" html_for="appointment-time">
                    "Appointment"
                </FieldLabel>
                // An hour with no free slot left is disabled whole, like 12.
                <TimePicker
                    id="appointment-time"
                    minute_step=30
                    min="09:00"
                    max="17:00"
                    is_time_disabled=is_unavailable
                    labelled_by="appointment-time-label"
                    described_by="appointment-time-description"
                />
                <FieldDescription attr:id="appointment-time-description">
                    "Lunch from 12:00 to 13:00 and times already booked are unavailable."
                </FieldDescription>
            </Field>
        </div>
    }
}
