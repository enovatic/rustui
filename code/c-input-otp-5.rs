use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInputOtp5() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Field>
                <FieldLabel html_for="four-digits">"4-Digit PIN"</FieldLabel>
                <FieldDescription>"Common pattern for PIN codes."</FieldDescription>
                <InputOTP attr:id="four-digits" max_length=4 pattern=REGEXP_ONLY_DIGITS>
                    <InputOTPGroup>
                        <InputOTPSlot index=0 />
                        <InputOTPSlot index=1 />
                        <InputOTPSlot index=2 />
                        <InputOTPSlot index=3 />
                    </InputOTPGroup>
                </InputOTP>
            </Field>
        </div>
    }
}
