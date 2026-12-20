use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CRadioGroup8() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs p-0">
            <RadioGroup default_value="standard">
                <FieldGroup class="gap-0">
                    <Field>
                        <FieldLabel class="px-4 py-3">
                            <RadioGroupItem value="standard" id="ship-standard" />
                            <FieldTitle>"Standard Shipping"</FieldTitle>
                        </FieldLabel>
                    </Field>
                    <Separator />
                    <Field>
                        <FieldLabel class="px-4 py-3">
                            <RadioGroupItem value="express" id="ship-express" />
                            <FieldTitle>"Express Shipping"</FieldTitle>
                        </FieldLabel>
                    </Field>
                    <Separator />
                    <Field>
                        <FieldLabel class="px-4 py-3">
                            <RadioGroupItem value="overnight" id="ship-overnight" />
                            <FieldTitle>"Overnight Shipping"</FieldTitle>
                        </FieldLabel>
                    </Field>
                </FieldGroup>
            </RadioGroup>
        </Card>
    }
}
