use leptos::prelude::*;
use rustui::*;

use leptos::web_sys::{FormData, SubmitEvent};

const ID: &str = "c-time-picker-12-field";
const LABEL: &str = "c-time-picker-12-label";
const HINT: &str = "c-time-picker-12-hint";

#[component]
pub fn CTimePicker12() -> impl IntoView {
    let invalid = RwSignal::new(false);
    let booked = RwSignal::new(None::<String>);
    let submit = move |ev: SubmitEvent| {
        ev.prevent_default();
        // The picker submits `HH:mm` under its `name`, or "" while empty.
        let Ok(data) = FormData::new_with_form(&event_target(&ev)) else { return };
        let time = data.get("deliveryTime").as_string().filter(|time| !time.is_empty());
        invalid.set(time.is_none());
        booked.set(time);
    };
    let picked = move |next: Option<String>| {
        // A pick clears the error; emptying the field waits for Submit.
        if next.is_some() {
            invalid.set(false);
        }
    };
    let reset = move |_| {
        // The picker returns to its default (empty) on the same reset.
        invalid.set(false);
        booked.set(None);
    };
    view! {
        // `novalidate`: the Field draws the error, not the browser bubble.
        <form novalidate class="mx-auto w-full max-w-sm" on:submit=submit on:reset=reset>
            <FieldGroup>
                <Field attr:data-invalid=move || invalid.get().then_some("true")>
                    <FieldLabel attr:id=LABEL html_for=ID>
                        "Delivery time"
                    </FieldLabel>
                    <TimePicker
                        id=ID
                        name="deliveryTime"
                        required=true
                        invalid=invalid
                        minute_step=30
                        min="08:00"
                        max="20:00"
                        labelled_by=LABEL
                        described_by=HINT
                        on_value_change=picked
                    />
                    // One id for both, so the description follows whichever shows.
                    {move || {
                        if invalid.get() {
                            view! { <FieldError attr:id=HINT>"Choose a delivery time to continue."</FieldError> }
                                .into_any()
                        } else {
                            view! {
                                <FieldDescription attr:id=HINT>
                                    "30-minute slots between 08:00 and 20:00."
                                </FieldDescription>
                            }
                                .into_any()
                        }
                    }}
                </Field>
                <div class="flex items-center gap-2">
                    <Button r#type="submit">"Submit"</Button>
                    <Button r#type="reset" variant=ButtonVariant::Outline>
                        "Reset"
                    </Button>
                    <p role="status" class="text-muted-foreground ms-auto min-w-0 truncate text-sm">
                        {move || booked.get().map(|time| format!("Delivery booked for {time}"))}
                    </p>
                </div>
            </FieldGroup>
        </form>
    }
}
