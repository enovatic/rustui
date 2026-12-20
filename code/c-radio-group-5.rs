use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CRadioGroup5() -> impl IntoView {
    view! {
        <RadioGroup default_value="blue" class="w-fit">
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem value="blue" id="color-blue" class="border-blue-500 data-checked:border-blue-500 [&_[data-slot=radio-group-indicator]]:text-blue-500" />
                <FieldLabel html_for="color-blue">"Blue"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem value="green" id="color-green" class="border-green-500 data-checked:border-green-500 [&_[data-slot=radio-group-indicator]]:text-green-500" />
                <FieldLabel html_for="color-green">"Green"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem value="yellow" id="color-yellow" class="border-yellow-500 data-checked:border-yellow-500 [&_[data-slot=radio-group-indicator]]:text-yellow-500" />
                <FieldLabel html_for="color-yellow">"Yellow"</FieldLabel>
            </Field>
        </RadioGroup>
    }
}
