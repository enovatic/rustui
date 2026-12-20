use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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
