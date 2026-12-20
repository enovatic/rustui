use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInputOtp1() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Field>
                <FieldLabel html_for="simple-otp">"Simple OTP"</FieldLabel>
                <InputOTP attr:id="simple-otp" max_length=6>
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
