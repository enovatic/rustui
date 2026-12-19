use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CTimePicker2() -> impl IntoView {
    view! {
        <div class="w-full max-w-xs">
            <Field>
                <FieldLabel attr:id="standup-time-label" html_for="standup-time">
                    "Standup time"
                </FieldLabel>
                // With no children the picker renders its own trigger and popover. `labelled_by` keeps the value in the trigger's
                // name, so it reads "Standup time 09:30" rather than the label alone.
                <TimePicker
                    id="standup-time"
                    labelled_by="standup-time-label"
                    described_by="standup-time-description"
                />
                <FieldDescription attr:id="standup-time-description">
                    "Reminders go out 10 minutes before."
                </FieldDescription>
            </Field>
        </div>
    }
}
