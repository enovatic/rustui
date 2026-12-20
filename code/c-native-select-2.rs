use leptos::prelude::*;
use rustui::*;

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
