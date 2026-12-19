use leptos::prelude::*;
use rustui::*;

const ID: &str = "c-time-picker-10-field";
const LABEL: &str = "c-time-picker-10-label";
const HINT: &str = "c-time-picker-10-hint";

#[component]
pub fn CTimePicker10() -> impl IntoView {
    // Only a committed value reaches this state. Column picks, Now and Clear stay a draft in the popover until OK, and closing
    // it discards them, so the roster never sees a half-made change.
    let shift_start = RwSignal::new(Some("08:00".to_string()));
    let status = move || match shift_start.get() {
        Some(start) => format!("Shift starts at {start}"),
        None => "No shift start set".to_string(),
    };
    view! {
        <div class="mx-auto flex w-full max-w-xs flex-col gap-3">
            <Field>
                <FieldLabel attr:id=LABEL html_for=ID>
                    "Shift start"
                </FieldLabel>
                // `require_confirm` also draws OK as the primary button.
                <TimePicker
                    id=ID
                    labelled_by=LABEL
                    described_by=HINT
                    value=shift_start
                    on_value_change=move |next| shift_start.set(next)
                    minute_step=15
                    require_confirm=true
                />
                <FieldDescription attr:id=HINT>"Changes apply when you press OK."</FieldDescription>
            </Field>
            // Announced once per applied change, not on every pick in the columns.
            <p role="status" class="text-muted-foreground text-sm">
                {status}
            </p>
        </div>
    }
}
