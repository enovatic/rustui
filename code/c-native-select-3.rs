use leptos::prelude::*;
use rustui::*;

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
