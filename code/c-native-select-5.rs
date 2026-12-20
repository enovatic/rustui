use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CNativeSelect5() -> impl IntoView {
    view! {
        <NativeSelect disabled=true class="w-full max-w-xs">
            <NativeSelectOption value="">"Disabled Select"</NativeSelectOption>
            <NativeSelectOption value="1">"Option 1"</NativeSelectOption>
        </NativeSelect>
    }
}
