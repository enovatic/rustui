use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInput24() -> impl IntoView {
    let is_focused = RwSignal::new(false);
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="pulsed-input">"Pulsed Background"</FieldLabel>
            <div class="relative">
                <div class=move || if is_focused.get() { "bg-primary/20 pointer-events-none absolute inset-0 rounded-md transition-opacity duration-300 opacity-0" } else { "bg-primary/20 pointer-events-none absolute inset-0 rounded-md transition-opacity duration-300 animate-pulse" } />
                <Input attr:id="pulsed-input" attr:placeholder="Animation stops on focus..." on:focus=move |_| is_focused.set(true) on:blur=move |_| is_focused.set(false) class="focus-visible:bg-background relative bg-transparent shadow-none transition-colors duration-300" />
            </div>
        </Field>
    }
}
