use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CNumberField1() -> impl IntoView {
    view! {
        <div class="w-full max-w-48">
            <NumberField default_value=5.0 min=0.0 max=100.0>
                <NumberFieldScrubArea label="Amount" />
                <NumberFieldGroup>
                    <NumberFieldDecrement />
                    <NumberFieldInput />
                    <NumberFieldIncrement />
                </NumberFieldGroup>
            </NumberField>
        </div>
    }
}
