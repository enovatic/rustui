use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInputOtp3() -> impl IntoView {
    let value = RwSignal::new("123456".to_string());
    view! {
        <div class="flex items-center justify-center">
            <Field>
                <FieldLabel html_for="multi-separator">"Multi-Separator"</FieldLabel>
                <InputOTP attr:id="multi-separator" max_length=6 value=value on_change=move |next| value.set(next)>
                    <InputOTPGroup>
                        <InputOTPSlot index=0 />
                        <InputOTPSlot index=1 />
                    </InputOTPGroup>
                    <InputOTPSeparator />
                    <InputOTPGroup>
                        <InputOTPSlot index=2 />
                        <InputOTPSlot index=3 />
                    </InputOTPGroup>
                    <InputOTPSeparator />
                    <InputOTPGroup>
                        <InputOTPSlot index=4 />
                        <InputOTPSlot index=5 />
                    </InputOTPGroup>
                </InputOTP>
            </Field>
        </div>
    }
}
