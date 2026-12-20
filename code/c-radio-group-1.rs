use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CRadioGroup1() -> impl IntoView {
    view! {
        <RadioGroup default_value="comfortable" class="w-fit">
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem value="default" id="r1" />
                <FieldLabel html_for="r1">"Default"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem value="comfortable" id="r2" />
                <FieldLabel html_for="r2">"Comfortable"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem value="compact" id="r3" />
                <FieldLabel html_for="r3">"Compact"</FieldLabel>
            </Field>
        </RadioGroup>
    }
}
