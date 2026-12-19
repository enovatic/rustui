use leptos::prelude::*;
use rustui::*;

const ID: &str = "c-time-picker-3-field";
const DESCRIPTION: &str = "c-time-picker-3-description";

#[component]
pub fn CTimePicker3() -> impl IntoView {
    let value = RwSignal::new(None::<String>);
    let status = move || match value.get() {
        Some(value) => format!("Pickup at {value}"),
        None => "No pickup time yet".to_string(),
    };
    view! {
        <div class="flex w-full max-w-xs flex-col gap-3">
            <Field>
                // `html_for` alone is enough: the input speaks its own value.
                <FieldLabel html_for=ID>"Pickup time"</FieldLabel>
                <TimePicker
                    id=ID
                    minute_step=5
                    value=value
                    on_value_change=move |next| value.set(next)
                    described_by=DESCRIPTION
                >
                    // Typed text commits on blur or Enter; unreadable text reverts. The popover anchors on the clock button
                    // at the end of the field, so `Align::End` keeps it under the field.
                    <TimePickerInput />
                    <TimePickerContent align=Align::End />
                </TimePicker>
                <FieldDescription attr:id=DESCRIPTION>
                    "Type 930, 14:30 or 2:30 pm. Times snap to 5 minutes."
                </FieldDescription>
            </Field>
            <p role="status" class="text-muted-foreground text-sm">
                {status}
            </p>
        </div>
    }
}
