// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/number-field (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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

#[component]
pub fn CNumberField3() -> impl IntoView {
    view! {
        <div class="w-full max-w-48">
            <NumberField default_value=5.0 min=0.0 max=100.0 size=NumberFieldSize::Lg>
                <NumberFieldScrubArea label="Large" />
                <NumberFieldGroup>
                    <NumberFieldDecrement />
                    <NumberFieldInput />
                    <NumberFieldIncrement />
                </NumberFieldGroup>
            </NumberField>
        </div>
    }
}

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

#[component]
pub fn CNumberField5() -> impl IntoView {
    view! {
        <div class="w-full max-w-48">
            <NumberField default_value=5.0 min=0.0 max=100.0>
                <NumberFieldScrubArea label="Amount" />
                <NumberFieldGroup>
                    <NumberFieldInput class="text-start" />
                    <div class="border-input bg-muted/30 rounded-lg m-px flex shrink-0 flex-col overflow-hidden border">
                        <NumberFieldIncrement class="border-input hover:bg-accent focus-visible:bg-accent flex h-3.5 w-full flex-1 shrink-0 items-center rounded-none! border-b px-1.5 leading-none">
                            <Icon icon=lucide::CHEVRON_UP_ICON class="size-3.5" />
                        </NumberFieldIncrement>
                        <NumberFieldDecrement class="hover:bg-accent focus-visible:bg-accent flex h-3.5 w-full flex-1 shrink-0 items-center rounded-none! px-1.5 leading-none">
                            <Icon icon=lucide::CHEVRON_DOWN_ICON class="size-3.5" />
                        </NumberFieldDecrement>
                    </div>
                </NumberFieldGroup>
            </NumberField>
        </div>
    }
}
