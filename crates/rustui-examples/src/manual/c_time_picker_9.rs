use leptos::prelude::*;
use rustui::icons::lucide;
use rustui::*;

#[component]
pub fn CTimePicker9() -> impl IntoView {
    view! {
        <div class="w-full max-w-xs">
            <Field>
                <FieldLabel attr:id="doors-open-label" html_for="doors-open">
                    "Doors open"
                </FieldLabel>
                // The zone is a fixed label, not a conversion: the value is the venue's wall-clock time. The label and the value
                // name the trigger, so the zone joins them as its description.
                <TimePicker
                    id="doors-open"
                    default_value="19:30"
                    labelled_by="doors-open-label"
                    described_by="doors-open-zone doors-open-description"
                >
                    <TimePickerTrigger>
                        <TimePickerValue />
                        <span id="doors-open-zone" class="text-muted-foreground ms-auto">
                            "Berlin time"
                        </span>
                        // Children replace the default value and clock, so the clock is added back; `data-icon` keeps the
                        // button's end padding.
                        <span data-icon="inline-end" aria-hidden="true" class="text-muted-foreground flex">
                            <Icon icon=lucide::CLOCK_ICON />
                        </span>
                    </TimePickerTrigger>
                    <TimePickerContent>
                        <TimePickerColumns />
                        // No Now: it would read the viewer's clock, not the venue's.
                        <TimePickerFooter>
                            <TimePickerClear />
                            <TimePickerConfirm />
                        </TimePickerFooter>
                    </TimePickerContent>
                </TimePicker>
                <FieldDescription attr:id="doors-open-description">
                    "Shown on every ticket in venue time, wherever the buyer is."
                </FieldDescription>
            </Field>
        </div>
    }
}
