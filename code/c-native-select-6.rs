use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CNativeSelect6() -> impl IntoView {
    view! {
        <NativeSelect attr:aria-invalid="true" class="w-full max-w-xs">
            <NativeSelectOption value="">"Invalid Select"</NativeSelectOption>
            <NativeSelectOption value="1">"Option 1"</NativeSelectOption>
        </NativeSelect>
    }
}
