use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCheckbox9() -> impl IntoView {
    view! {
        <FieldGroup class="max-w-xs">
            <FieldLabel>
                <Field orientation=FieldOrientation::Horizontal>
                    <Checkbox default_checked=true />
                    <FieldContent>
                        <FieldTitle>"Enable notifications"</FieldTitle>
                        <FieldDescription>
                            "You can enable or disable notifications at any time."
                        </FieldDescription>
                    </FieldContent>
                </Field>
            </FieldLabel>
        </FieldGroup>
    }
}
