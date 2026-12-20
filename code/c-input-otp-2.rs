use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInputOtp2() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Field>
                <FieldLabel html_for="digits-only">"Digits Only"</FieldLabel>
                <InputOTP attr:id="digits-only" max_length=6 pattern=REGEXP_ONLY_DIGITS>
                    <InputOTPGroup>
                        <InputOTPSlot index=0 />
                        <InputOTPSlot index=1 />
                        <InputOTPSlot index=2 />
                        <InputOTPSlot index=3 />
                        <InputOTPSlot index=4 />
                        <InputOTPSlot index=5 />
                    </InputOTPGroup>
                </InputOTP>
            </Field>
        </div>
    }
}
