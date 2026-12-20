use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInputOtp4() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Field>
                <FieldLabel html_for="alphanumeric">"Alphanumeric OTP"</FieldLabel>
                <FieldDescription>"Accepts both letters and numbers."</FieldDescription>
                <InputOTP attr:id="alphanumeric" max_length=6 pattern=REGEXP_ONLY_DIGITS_AND_CHARS>
                    <InputOTPGroup>
                        <InputOTPSlot index=0 />
                        <InputOTPSlot index=1 />
                        <InputOTPSlot index=2 />
                    </InputOTPGroup>
                    <InputOTPSeparator />
                    <InputOTPGroup>
                        <InputOTPSlot index=3 />
                        <InputOTPSlot index=4 />
                        <InputOTPSlot index=5 />
                    </InputOTPGroup>
                </InputOTP>
            </Field>
        </div>
    }
}
