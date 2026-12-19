use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CEmojiPicker1() -> impl IntoView {
    // Nothing echoes the value: the footer preview falls back to it and the panel announces each pick.
    let value = RwSignal::new(None::<String>);
    view! {
        // Card has no flush size, so `py-0` keeps its padding off the panel's own insets.
        <Card class="w-fit py-0">
            <EmojiPicker value=value on_value_change=move |next| value.set(next)>
                <EmojiPickerPanel />
            </EmojiPicker>
        </Card>
    }
}
