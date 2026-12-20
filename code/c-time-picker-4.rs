use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CTimePicker4() -> impl IntoView {
    view! {
        <div class="w-full max-w-xs">
            <Field>
                <FieldLabel attr:id="stream-live-label" html_for="stream-live">
                    "Stream goes live"
                </FieldLabel>
                // Only the display is 12-hour: the trigger shows 02:45:30 PM while the value stays 24-hour `HH:mm:ss`, "14:45:30".
                // The popover gets 4 columns, hour, minute, second and AM/PM.
                <TimePicker
                    id="stream-live"
                    hour_cycle=TimePickerHourCycle::H12
                    granularity=TimePickerGranularity::Second
                    default_value="14:45:30"
                    labelled_by="stream-live-label"
                    described_by="stream-live-description"
                />
                <FieldDescription attr:id="stream-live-description">
                    "Pick the exact second the broadcast starts."
                </FieldDescription>
            </Field>
        </div>
    }
}
