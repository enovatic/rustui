use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CRadioGroup4() -> impl IntoView {
    view! {
        <RadioGroup default_value="email" class="w-fit">
            <Field orientation=FieldOrientation::Horizontal attr:data-invalid="true">
                <RadioGroupItem value="email" id="invalid-r1" attr:aria-invalid="true" />
                <FieldLabel html_for="invalid-r1">"Email only"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal attr:data-invalid="true">
                <RadioGroupItem value="sms" id="invalid-r2" attr:aria-invalid="true" />
                <FieldLabel html_for="invalid-r2">"SMS only"</FieldLabel>
            </Field>
        </RadioGroup>
    }
}
