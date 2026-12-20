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
