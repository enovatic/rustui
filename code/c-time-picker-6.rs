use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CTimePicker6() -> impl IntoView {
    view! {
        <div class="w-full max-w-xs">
            <Field>
                <FieldLabel attr:id="pickup-time-label" html_for="pickup-time">
                    "Pickup time"
                </FieldLabel>
                // Hours outside the window are disabled. With no value the columns open on 08:30, the first time that can be chosen,
                // and picking 08 lands on 08:30 because 08:00 and 08:15 are before opening.
                <TimePicker
                    id="pickup-time"
                    minute_step=15
                    min="08:30"
                    max="17:30"
                    labelled_by="pickup-time-label"
                    described_by="pickup-time-description"
                />
                <FieldDescription attr:id="pickup-time-description">
                    "Open 08:30 to 17:30."
                </FieldDescription>
            </Field>
        </div>
    }
}
