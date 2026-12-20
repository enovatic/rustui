use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CRadioGroup16() -> impl IntoView {
    view! {
        <RadioGroup default_value="viewer" class="mx-auto flex w-auto flex-wrap items-center gap-6">
            <Field orientation=FieldOrientation::Horizontal class="w-auto">
                <RadioGroupItem value="admin" id="role-admin" />
                <FieldLabel html_for="role-admin" class="cursor-pointer">"Admin"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal class="w-auto">
                <RadioGroupItem value="editor" id="role-editor" />
                <FieldLabel html_for="role-editor" class="cursor-pointer">"Editor"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal class="w-auto">
                <RadioGroupItem value="viewer" id="role-viewer" />
                <FieldLabel html_for="role-viewer" class="cursor-pointer">"Viewer"</FieldLabel>
            </Field>
        </RadioGroup>
    }
}
