// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/input-otp (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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

#[component]
pub fn CInputOtp6() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Card class="mx-auto w-full max-w-md">
                <CardHeader>
                    <CardTitle>"Verify your login"</CardTitle>
                    <CardDescription>
                        "Enter the verification code we sent to your email address:"
                        {" "}
                        <span class="text-foreground font-medium">"m@example.com"</span>
                        "."
                    </CardDescription>
                </CardHeader>
                <CardContent>
                    <form>
                        <Field>
                            <div class="flex items-center justify-between">
                                <FieldLabel html_for="otp-verification">"Verification code"</FieldLabel>
                                <Button variant=ButtonVariant::Outline size=ButtonSize::Xs>
                                    <Icon icon=lucide::REFRESH_CW_ICON attr:data-icon="inline-start" />
                                    "Resend Code"
                                </Button>
                            </div>
                            <InputOTP max_length=6 attr:id="otp-verification" attr:required="">
                                <InputOTPGroup class="*:data-[slot=input-otp-slot]:h-9 *:data-[slot=input-otp-slot]:w-11 *:data-[slot=input-otp-slot]:text-xl">
                                    <InputOTPSlot index=0 />
                                    <InputOTPSlot index=1 />
                                    <InputOTPSlot index=2 />
                                </InputOTPGroup>
                                <InputOTPSeparator />
                                <InputOTPGroup class="*:data-[slot=input-otp-slot]:h-9 *:data-[slot=input-otp-slot]:w-11 *:data-[slot=input-otp-slot]:text-xl">
                                    <InputOTPSlot index=3 />
                                    <InputOTPSlot index=4 />
                                    <InputOTPSlot index=5 />
                                </InputOTPGroup>
                            </InputOTP>
                        </Field>
                    </form>
                </CardContent>
                <CardFooter class="flex-col gap-2">
                    <Button r#type="submit" class="w-full">"Verify"</Button>
                    <div class="text-muted-foreground">
                        "Having trouble signing in?"
                        {" "}
                        <a href="#" class="text-primary underline-offset-4 transition-colors hover:underline">
                            "Contact support"
                        </a>
                    </div>
                </CardFooter>
            </Card>
        </div>
    }
}
