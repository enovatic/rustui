use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CRadioGroup6() -> impl IntoView {
    view! {
        <FieldSet class="w-full max-w-xs">
            <FieldLegend>"Battery Level"</FieldLegend>
            <FieldDescription>"Choose your preferred battery level."</FieldDescription>
            <RadioGroup default_value="medium">
                <Field orientation=FieldOrientation::Horizontal>
                    <RadioGroupItem value="high" id="battery-high" />
                    <FieldLabel html_for="battery-high">"High"</FieldLabel>
                </Field>
                <Field orientation=FieldOrientation::Horizontal>
                    <RadioGroupItem value="medium" id="battery-medium" />
                    <FieldLabel html_for="battery-medium">"Medium"</FieldLabel>
                </Field>
                <Field orientation=FieldOrientation::Horizontal>
                    <RadioGroupItem value="low" id="battery-low" />
                    <FieldLabel html_for="battery-low">"Low"</FieldLabel>
                </Field>
            </RadioGroup>
        </FieldSet>
    }
}
