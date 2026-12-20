use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CNumberField2() -> impl IntoView {
    view! {
        <div class="w-full max-w-48">
            <NumberField default_value=5.0 min=0.0 max=100.0 size=NumberFieldSize::Sm>
                <NumberFieldScrubArea label="Small" />
                <NumberFieldGroup>
                    <NumberFieldDecrement />
                    <NumberFieldInput />
                    <NumberFieldIncrement />
                </NumberFieldGroup>
            </NumberField>
        </div>
    }
}
