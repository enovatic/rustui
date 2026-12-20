use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CNativeSelect4() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel html_for="native-select-country">"Country"</FieldLabel>
            <NativeSelect attr:id="native-select-country">
                <NativeSelectOption value="">"Select a country"</NativeSelectOption>
                <NativeSelectOption value="us">"United States"</NativeSelectOption>
                <NativeSelectOption value="uk">"United Kingdom"</NativeSelectOption>
                <NativeSelectOption value="ca">"Canada"</NativeSelectOption>
            </NativeSelect>
            <FieldDescription>"Select your country of residence."</FieldDescription>
        </Field>
    }
}
