use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CRadioGroup2() -> impl IntoView {
    view! {
        <RadioGroup default_value="comfortable" class="w-fit">
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem value="default" id="disabled-r1" />
                <FieldLabel html_for="disabled-r1">"Default"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal attr:data-disabled="true">
                <RadioGroupItem value="comfortable" disabled=true id="disabled-r2" />
                <FieldLabel html_for="disabled-r2">"Comfortable"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem value="compact" id="disabled-r3" />
                <FieldLabel html_for="disabled-r3">"Compact"</FieldLabel>
            </Field>
        </RadioGroup>
    }
}
