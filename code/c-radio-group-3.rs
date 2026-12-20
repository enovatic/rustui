use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CRadioGroup3() -> impl IntoView {
    view! {
        <RadioGroup default_value="comfortable" class="w-fit">
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem value="default" id="desc-r1" />
                <FieldContent>
                    <FieldLabel html_for="desc-r1">"Default"</FieldLabel>
                    <FieldDescription>"Standard spacing for most use cases."</FieldDescription>
                </FieldContent>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem value="comfortable" id="desc-r2" />
                <FieldContent>
                    <FieldLabel html_for="desc-r2">"Comfortable"</FieldLabel>
                    <FieldDescription>"More space between elements."</FieldDescription>
                </FieldContent>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem value="compact" id="desc-r3" />
                <FieldContent>
                    <FieldLabel html_for="desc-r3">"Compact"</FieldLabel>
                    <FieldDescription>"Minimal spacing for dense layouts."</FieldDescription>
                </FieldContent>
            </Field>
        </RadioGroup>
    }
}
