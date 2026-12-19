// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/field (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CField1() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <FieldGroup>
                <Field>
                    <FieldLabel html_for="profile-name">
                        "Full Name "
                        <span class="text-destructive">"*"</span>
                    </FieldLabel>
                    <Input attr:id="profile-name" attr:placeholder="Enter your full name" attr:required="" />
                    <FieldDescription>"This name will be displayed on your public profile."</FieldDescription>
                </Field>
                <Field>
                    <FieldLabel html_for="profile-username">"Username"</FieldLabel>
                    <InputGroup>
                        <InputGroupAddon>
                            <InputGroupText>"@"</InputGroupText>
                        </InputGroupAddon>
                        <InputGroupInput attr:id="profile-username" attr:placeholder="username" />
                    </InputGroup>
                    <FieldDescription class="text-success">"Username is available."</FieldDescription>
                </Field>
                <Field attr:data-invalid="true">
                    <FieldLabel html_for="profile-email">"Email Address"</FieldLabel>
                    <InputGroup>
                        <InputGroupInput attr:id="profile-email" attr:placeholder="email" />
                        <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                            <InputGroupText>"@gmail.com"</InputGroupText>
                        </InputGroupAddon>
                    </InputGroup>
                    <FieldDescription>"Please enter a valid email address."</FieldDescription>
                </Field>
            </FieldGroup>
        </div>
    }
}

#[component]
pub fn CField2() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <FieldGroup>
                <Field>
                    <FieldLabel html_for="ticket-subject">"Subject"</FieldLabel>
                    <Input attr:id="ticket-subject" attr:placeholder="Briefly describe the issue" />
                    <FieldDescription>"Use a clear and descriptive subject line."</FieldDescription>
                </Field>
                <Field>
                    <div class="flex items-center justify-between">
                        <FieldLabel html_for="ticket-message">"Message"</FieldLabel>
                        <span class="text-muted-foreground text-xs">"0/500"</span>
                    </div>
                    <Textarea attr:id="ticket-message" attr:placeholder="Tell us more about your problem…" class="min-h-[120px]" />
                    <FieldDescription>
                        "Include any relevant details to help us resolve your issue."
                    </FieldDescription>
                </Field>
            </FieldGroup>
        </div>
    }
}

#[component]
pub fn CField3() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <FieldGroup>
                <Field>
                    <FieldLabel html_for="plan-selection">"Subscription Plan"</FieldLabel>
                    <Select default_value="pro">
                        <SelectTrigger id="plan-selection">
                            <SelectValue placeholder="Select a plan" />
                        </SelectTrigger>
                        <SelectContent>
                            <SelectItem value="free">"Free - Basic features"</SelectItem>
                            <SelectItem value="pro">"Pro - Advanced tools"</SelectItem>
                            <SelectItem value="enterprise">"Enterprise - Custom solutions"</SelectItem>
                        </SelectContent>
                    </Select>
                    <FieldDescription>"Choose the plan that best fits your needs."</FieldDescription>
                </Field>
                <Field>
                    <FieldLabel html_for="billing-cycle">"Billing Cycle"</FieldLabel>
                    <Select default_value="yearly">
                        <SelectTrigger id="billing-cycle">
                            <SelectValue placeholder="Select billing cycle" />
                        </SelectTrigger>
                        <SelectContent>
                            <SelectItem value="monthly">"Monthly billing"</SelectItem>
                            <SelectItem value="yearly">"Yearly billing (Save 20%)"</SelectItem>
                        </SelectContent>
                    </Select>
                    <FieldDescription>"Billing cycles can be changed at any time."</FieldDescription>
                </Field>
            </FieldGroup>
        </div>
    }
}

#[component]
pub fn CField4() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <FieldGroup>
                <FieldSet>
                    <FieldLegend variant=FieldLegendVariant::Label>"Email Notifications"</FieldLegend>
                    <FieldGroup class="gap-4">
                        <Field orientation=FieldOrientation::Horizontal>
                            <Checkbox id="notify-updates" default_checked=true />
                            <FieldContent>
                                <FieldTitle>"Product updates"</FieldTitle>
                                <FieldDescription>
                                    "Receive emails about new features and improvements."
                                </FieldDescription>
                            </FieldContent>
                        </Field>
                        <Field orientation=FieldOrientation::Horizontal>
                            <Checkbox id="notify-security" default_checked=true disabled=true />
                            <FieldContent>
                                <FieldTitle>"Security alerts"</FieldTitle>
                                <FieldDescription>
                                    "Critical security notifications cannot be disabled."
                                </FieldDescription>
                            </FieldContent>
                        </Field>
                    </FieldGroup>
                </FieldSet>
                <FieldSet>
                    <FieldLegend variant=FieldLegendVariant::Label>"Profile Privacy"</FieldLegend>
                    <RadioGroup default_value="public">
                        <FieldGroup class="gap-2">
                            <Field orientation=FieldOrientation::Horizontal>
                                <RadioGroupItem value="public" id="privacy-public" />
                                <FieldLabel html_for="privacy-public" class="font-normal">
                                    "Public - visible to everyone"
                                </FieldLabel>
                            </Field>
                            <Field orientation=FieldOrientation::Horizontal>
                                <RadioGroupItem value="private" id="privacy-private" />
                                <FieldLabel html_for="privacy-private" class="font-normal">
                                    "Private - only visible to you"
                                </FieldLabel>
                            </Field>
                        </FieldGroup>
                    </RadioGroup>
                </FieldSet>
            </FieldGroup>
        </div>
    }
}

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

#[component]
pub fn CField7() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <FieldGroup>
                <Field>
                    <FieldLabel html_for="settings-name">
                        "Display Name "
                        <span class="text-destructive">"*"</span>
                    </FieldLabel>
                    <Input attr:id="settings-name" attr:value="Alex Johnson" />
                    <FieldDescription>"This is your public display name."</FieldDescription>
                </Field>
                <Field attr:data-invalid="true">
                    <FieldLabel html_for="settings-slug">"URL Slug"</FieldLabel>
                    <Input attr:id="settings-slug" attr:value="alex johnson" />
                    <FieldError>"Slug can only contain lowercase letters, numbers, and hyphens."</FieldError>
                </Field>
                <Field>
                    <div class="flex items-center justify-between">
                        <FieldLabel html_for="settings-bio">"Bio"</FieldLabel>
                        <span class="text-muted-foreground text-xs">"24/160"</span>
                    </div>
                    <Textarea attr:id="settings-bio" class="min-h-[80px]">
                        "Software engineer & open source contributor."
                    </Textarea>
                    <FieldDescription>"Brief description for your profile."</FieldDescription>
                </Field>
                <FieldSeparator />
                <Field orientation=FieldOrientation::Horizontal>
                    <FieldContent>
                        <FieldTitle>"Email Notifications"</FieldTitle>
                        <FieldDescription>"Receive emails about account activity."</FieldDescription>
                    </FieldContent>
                    <Switch id="settings-email-notif" default_checked=true />
                </Field>
                <Field orientation=FieldOrientation::Horizontal>
                    <FieldContent>
                        <FieldTitle>"Marketing Emails"</FieldTitle>
                        <FieldDescription>"Receive emails about new features and tips."</FieldDescription>
                    </FieldContent>
                    <Switch id="settings-marketing" />
                </Field>
                <FieldSeparator />
                <Field orientation=FieldOrientation::Horizontal>
                    <Checkbox id="settings-terms" />
                    <FieldContent>
                        <FieldTitle>"Terms of Service"</FieldTitle>
                        <FieldDescription>
                            "I agree to the "
                            <a href="#">"Terms of Service"</a>
                            " and"
                            {" "}
                            <a href="#">"Privacy Policy"</a>
                            "."
                        </FieldDescription>
                    </FieldContent>
                </Field>
                <Button class="w-full">"Save Changes"</Button>
            </FieldGroup>
        </div>
    }
}

#[component]
pub fn CField8() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <FieldGroup>
                <FieldSet>
                    <FieldLegend variant=FieldLegendVariant::Label>"Access Permissions"</FieldLegend>
                    <FieldDescription>"Configure what this role can access."</FieldDescription>
                    <FieldGroup class="gap-4">
                        <Field orientation=FieldOrientation::Horizontal>
                            <Checkbox id="perm-read" default_checked=true />
                            <FieldContent>
                                <FieldTitle>"Read"</FieldTitle>
                                <FieldDescription>
                                    "View resources and data. Cannot make changes."
                                </FieldDescription>
                            </FieldContent>
                        </Field>
                        <Field orientation=FieldOrientation::Horizontal>
                            <Checkbox id="perm-write" default_checked=true />
                            <FieldContent>
                                <FieldTitle>"Write"</FieldTitle>
                                <FieldDescription>
                                    "Create and edit resources. Requires read access."
                                </FieldDescription>
                            </FieldContent>
                        </Field>
                        <Field orientation=FieldOrientation::Horizontal>
                            <Checkbox id="perm-delete" />
                            <FieldContent>
                                <FieldTitle>"Delete"</FieldTitle>
                                <FieldDescription>
                                    "Permanently remove resources. This action is irreversible."
                                </FieldDescription>
                            </FieldContent>
                        </Field>
                        <Field orientation=FieldOrientation::Horizontal>
                            <Checkbox id="perm-admin" disabled=true />
                            <FieldContent>
                                <FieldTitle>"Admin"</FieldTitle>
                                <FieldDescription>
                                    "Full access to all settings. Only available to owners."
                                </FieldDescription>
                            </FieldContent>
                        </Field>
                    </FieldGroup>
                </FieldSet>
            </FieldGroup>
        </div>
    }
}

#[component]
pub fn CField9() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-lg">
            <FieldGroup>
                <Field orientation=FieldOrientation::Responsive>
                    <FieldLabel html_for="resp-first">"First Name"</FieldLabel>
                    <Input attr:id="resp-first" attr:placeholder="First name" />
                </Field>
                <Field orientation=FieldOrientation::Responsive>
                    <FieldLabel html_for="resp-last">"Last Name"</FieldLabel>
                    <Input attr:id="resp-last" attr:placeholder="Last name" />
                </Field>
                <Field orientation=FieldOrientation::Responsive>
                    <FieldLabel html_for="resp-email">"Email"</FieldLabel>
                    <Input attr:id="resp-email" r#type="email" attr:placeholder="you@example.com" />
                </Field>
                <Field orientation=FieldOrientation::Responsive>
                    <FieldLabel html_for="resp-role">"Role"</FieldLabel>
                    <Select default_value="member">
                        <SelectTrigger id="resp-role">
                            <SelectValue placeholder="Select role" />
                        </SelectTrigger>
                        <SelectContent>
                            <SelectItem value="admin">"Admin"</SelectItem>
                            <SelectItem value="member">"Member"</SelectItem>
                            <SelectItem value="viewer">"Viewer"</SelectItem>
                        </SelectContent>
                    </Select>
                </Field>
                <FieldSeparator />
                <FieldDescription>
                    "The invited member will receive an email with a link to join."
                </FieldDescription>
                <div class="flex justify-end gap-2">
                    <Button variant=ButtonVariant::Outline>"Cancel"</Button>
                    <Button>"Send Invite"</Button>
                </div>
            </FieldGroup>
        </div>
    }
}

#[component]
pub fn CField10() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <FieldGroup>
                <FieldSet>
                    <FieldLegend variant=FieldLegendVariant::Label>"Notification Channels"</FieldLegend>
                    <FieldGroup class="gap-4">
                        <Field orientation=FieldOrientation::Horizontal>
                            <FieldContent>
                                <FieldTitle>"Push Notifications"</FieldTitle>
                                <FieldDescription>
                                    "Alerts sent to your device in real time."
                                </FieldDescription>
                            </FieldContent>
                            <Switch id="notif-push" default_checked=true />
                        </Field>
                        <Field orientation=FieldOrientation::Horizontal>
                            <FieldContent>
                                <FieldTitle>"Email Digest"</FieldTitle>
                                <FieldDescription>
                                    "A daily summary of activity sent to your inbox."
                                </FieldDescription>
                            </FieldContent>
                            <Switch id="notif-email" default_checked=true />
                        </Field>
                        <Field orientation=FieldOrientation::Horizontal>
                            <FieldContent>
                                <FieldTitle>"SMS Alerts"</FieldTitle>
                                <FieldDescription>
                                    "Text messages for critical notifications only."
                                </FieldDescription>
                            </FieldContent>
                            <Switch id="notif-sms" />
                        </Field>
                    </FieldGroup>
                </FieldSet>
                <FieldSeparator />
                <FieldSet>
                    <FieldLegend variant=FieldLegendVariant::Label>"Notify me about"</FieldLegend>
                    <FieldGroup class="gap-4">
                        <Field orientation=FieldOrientation::Horizontal>
                            <Checkbox id="notif-comments" default_checked=true />
                            <FieldContent>
                                <FieldTitle>"Comments"</FieldTitle>
                                <FieldDescription>"When someone comments on your posts."</FieldDescription>
                            </FieldContent>
                        </Field>
                        <Field orientation=FieldOrientation::Horizontal>
                            <Checkbox id="notif-mentions" default_checked=true />
                            <FieldContent>
                                <FieldTitle>"Mentions"</FieldTitle>
                                <FieldDescription>
                                    "When someone mentions you in a conversation."
                                </FieldDescription>
                            </FieldContent>
                        </Field>
                        <Field orientation=FieldOrientation::Horizontal>
                            <Checkbox id="notif-updates" />
                            <FieldContent>
                                <FieldTitle>"Product Updates"</FieldTitle>
                                <FieldDescription>
                                    "News about new features and improvements."
                                </FieldDescription>
                            </FieldContent>
                        </Field>
                    </FieldGroup>
                </FieldSet>
            </FieldGroup>
        </div>
    }
}

#[component]
pub fn CField11() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <FieldGroup>
                <Field attr:data-invalid="true">
                    <FieldLabel html_for="val-email">
                        "Email "
                        <span class="text-destructive">"*"</span>
                    </FieldLabel>
                    <InputGroup>
                        <InputGroupAddon>
                            <Icon icon=lucide::MAIL_ICON decorative=false attr:aria-hidden="true" />
                        </InputGroupAddon>
                        <InputGroupInput attr:id="val-email" r#type="email" attr:value="invalid-email" attr:placeholder="you@example.com" />
                    </InputGroup>
                    <FieldError>"Please enter a valid email address."</FieldError>
                </Field>
                <Field attr:data-invalid="true">
                    <FieldLabel html_for="val-password">
                        "Password "
                        <span class="text-destructive">"*"</span>
                    </FieldLabel>
                    <InputGroup>
                        <InputGroupAddon>
                            <Icon icon=lucide::LOCK_ICON decorative=false attr:aria-hidden="true" />
                        </InputGroupAddon>
                        <InputGroupInput attr:id="val-password" r#type="password" attr:value="short" attr:placeholder="Enter password" />
                    </InputGroup>
                    <FieldError errors=vec!["Must be at least 8 characters.".to_string(), "Must contain at least one number.".to_string()] />
                </Field>
                <Field>
                    <FieldLabel html_for="val-confirm">"Confirm Password"</FieldLabel>
                    <InputGroup>
                        <InputGroupAddon>
                            <Icon icon=lucide::LOCK_ICON decorative=false attr:aria-hidden="true" />
                        </InputGroupAddon>
                        <InputGroupInput attr:id="val-confirm" r#type="password" attr:placeholder="Repeat password" />
                    </InputGroup>
                    <FieldDescription>"Re-enter your password to confirm."</FieldDescription>
                </Field>
                <Button class="w-full">"Create Account"</Button>
            </FieldGroup>
        </div>
    }
}
