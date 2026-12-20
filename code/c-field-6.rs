use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CField6() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <FieldGroup>
                <Field>
                    <FieldLabel html_for="verification-method">"Verification Method"</FieldLabel>
                    <NativeSelect attr:id="verification-method" default_value="email">
                        <NativeSelectOption value="email">"Email Address"</NativeSelectOption>
                        <NativeSelectOption value="sms">"SMS Text Message"</NativeSelectOption>
                        <NativeSelectOption value="app">"Authenticator App"</NativeSelectOption>
                    </NativeSelect>
                    <FieldDescription>"Choose how you want to receive your security code."</FieldDescription>
                </Field>
                <Field>
                    <FieldLabel html_for="otp-code">"Security Code"</FieldLabel>
                    <InputOTP attr:id="otp-code" max_length=6>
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
                    <FieldDescription>"Enter the 6-digit code to verify your identity."</FieldDescription>
                </Field>
            </FieldGroup>
        </div>
    }
}
