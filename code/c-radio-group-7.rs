use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CRadioGroup7() -> impl IntoView {
    view! {
        <RadioGroup default_value="plus" class="w-full max-w-xs">
            <FieldLabel html_for="plus-plan">
                <Field orientation=FieldOrientation::Horizontal>
                    <FieldContent>
                        <FieldTitle>"Plus"</FieldTitle>
                        <FieldDescription>"For individuals and small teams."</FieldDescription>
                    </FieldContent>
                    <RadioGroupItem value="plus" id="plus-plan" />
                </Field>
            </FieldLabel>
            <FieldLabel html_for="pro-plan">
                <Field orientation=FieldOrientation::Horizontal>
                    <FieldContent>
                        <FieldTitle>"Pro"</FieldTitle>
                        <FieldDescription>"For growing businesses."</FieldDescription>
                    </FieldContent>
                    <RadioGroupItem value="pro" id="pro-plan" />
                </Field>
            </FieldLabel>
        </RadioGroup>
    }
}
