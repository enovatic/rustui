// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/native-select (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CNativeSelect1() -> impl IntoView {
    view! {
        <NativeSelect class="w-full max-w-xs">
            <NativeSelectOption value="">"Select a fruit"</NativeSelectOption>
            <NativeSelectOption value="apple">"Apple"</NativeSelectOption>
            <NativeSelectOption value="banana">"Banana"</NativeSelectOption>
            <NativeSelectOption value="blueberry">"Blueberry"</NativeSelectOption>
            <NativeSelectOption value="grapes" disabled=true>"Grapes"</NativeSelectOption>
            <NativeSelectOption value="pineapple">"Pineapple"</NativeSelectOption>
        </NativeSelect>
    }
}

#[component]
pub fn CNativeSelect2() -> impl IntoView {
    view! {
        <NativeSelect class="w-full max-w-xs">
            <NativeSelectOption value="">"Select a food"</NativeSelectOption>
            <NativeSelectOptGroup label="Fruits">
                <NativeSelectOption value="apple">"Apple"</NativeSelectOption>
                <NativeSelectOption value="banana">"Banana"</NativeSelectOption>
                <NativeSelectOption value="blueberry">"Blueberry"</NativeSelectOption>
            </NativeSelectOptGroup>
            <NativeSelectOptGroup label="Vegetables">
                <NativeSelectOption value="carrot">"Carrot"</NativeSelectOption>
                <NativeSelectOption value="broccoli">"Broccoli"</NativeSelectOption>
                <NativeSelectOption value="spinach">"Spinach"</NativeSelectOption>
            </NativeSelectOptGroup>
        </NativeSelect>
    }
}

#[component]
pub fn CNativeSelect3() -> impl IntoView {
    view! {
        <NativeSelect size=NativeSelectSize::Sm class="w-full max-w-xs">
            <NativeSelectOption value="">"Small Select"</NativeSelectOption>
            <NativeSelectOption value="1">"Option 1"</NativeSelectOption>
            <NativeSelectOption value="2">"Option 2"</NativeSelectOption>
        </NativeSelect>
    }
}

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

#[component]
pub fn CNativeSelect5() -> impl IntoView {
    view! {
        <NativeSelect disabled=true class="w-full max-w-xs">
            <NativeSelectOption value="">"Disabled Select"</NativeSelectOption>
            <NativeSelectOption value="1">"Option 1"</NativeSelectOption>
        </NativeSelect>
    }
}

#[component]
pub fn CNativeSelect6() -> impl IntoView {
    view! {
        <NativeSelect attr:aria-invalid="true" class="w-full max-w-xs">
            <NativeSelectOption value="">"Invalid Select"</NativeSelectOption>
            <NativeSelectOption value="1">"Option 1"</NativeSelectOption>
        </NativeSelect>
    }
}
