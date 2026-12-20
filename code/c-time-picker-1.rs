use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CTimePicker1() -> impl IntoView {
    // `HH:mm` in 24-hour time, or `None` once Clear empties it. Preselected so each column opens centered on its selected row.
    let value = RwSignal::new(Some("14:30".to_string()));
    let status = move || match value.get() {
        Some(value) => format!("Meeting at {value}"),
        None => "No meeting time set".to_string(),
    };
    view! {
        <div class="flex flex-col items-center gap-3">
            // `py-0` lets the panel sit flush, so it reads like the popover.
            <Card class="w-fit py-0">
                <TimePicker value=value on_value_change=move |next| value.set(next) label="Meeting time">
                    <TimePickerPanel />
                </TimePicker>
            </Card>
            <p role="status" class="text-muted-foreground text-sm">
                {status}
            </p>
        </div>
    }
}
