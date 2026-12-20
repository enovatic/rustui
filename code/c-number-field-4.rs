use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CNumberField4() -> impl IntoView {
    view! {
        <div class="w-full max-w-48">
            <NumberField default_value=5.0 min=0.0 max=100.0>
                <NumberFieldScrubArea label="Amount" />
                <NumberFieldGroup>
                    <NumberFieldInput class="text-left" />
                    <NumberFieldDecrement class="rounded-none!" />
                    <NumberFieldIncrement />
                </NumberFieldGroup>
            </NumberField>
        </div>
    }
}
