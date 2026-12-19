// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/radio-group (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CRadioGroup1() -> impl IntoView {
    view! {
        <RadioGroup default_value="comfortable" class="w-fit">
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem value="default" id="r1" />
                <FieldLabel html_for="r1">"Default"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem value="comfortable" id="r2" />
                <FieldLabel html_for="r2">"Comfortable"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem value="compact" id="r3" />
                <FieldLabel html_for="r3">"Compact"</FieldLabel>
            </Field>
        </RadioGroup>
    }
}

#[component]
pub fn CRadioGroup2() -> impl IntoView {
    view! {
        <RadioGroup default_value="comfortable" class="w-fit">
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem value="default" id="disabled-r1" />
                <FieldLabel html_for="disabled-r1">"Default"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal attr:data-disabled="true">
                <RadioGroupItem value="comfortable" disabled=true id="disabled-r2" />
                <FieldLabel html_for="disabled-r2">"Comfortable"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem value="compact" id="disabled-r3" />
                <FieldLabel html_for="disabled-r3">"Compact"</FieldLabel>
            </Field>
        </RadioGroup>
    }
}

#[component]
pub fn CRadioGroup3() -> impl IntoView {
    view! {
        <RadioGroup default_value="comfortable" class="w-fit">
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem value="default" id="desc-r1" />
                <FieldContent>
                    <FieldLabel html_for="desc-r1">"Default"</FieldLabel>
                    <FieldDescription>"Standard spacing for most use cases."</FieldDescription>
                </FieldContent>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem value="comfortable" id="desc-r2" />
                <FieldContent>
                    <FieldLabel html_for="desc-r2">"Comfortable"</FieldLabel>
                    <FieldDescription>"More space between elements."</FieldDescription>
                </FieldContent>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem value="compact" id="desc-r3" />
                <FieldContent>
                    <FieldLabel html_for="desc-r3">"Compact"</FieldLabel>
                    <FieldDescription>"Minimal spacing for dense layouts."</FieldDescription>
                </FieldContent>
            </Field>
        </RadioGroup>
    }
}

#[component]
pub fn CRadioGroup4() -> impl IntoView {
    view! {
        <RadioGroup default_value="email" class="w-fit">
            <Field orientation=FieldOrientation::Horizontal attr:data-invalid="true">
                <RadioGroupItem value="email" id="invalid-r1" attr:aria-invalid="true" />
                <FieldLabel html_for="invalid-r1">"Email only"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal attr:data-invalid="true">
                <RadioGroupItem value="sms" id="invalid-r2" attr:aria-invalid="true" />
                <FieldLabel html_for="invalid-r2">"SMS only"</FieldLabel>
            </Field>
        </RadioGroup>
    }
}

#[component]
pub fn CRadioGroup5() -> impl IntoView {
    view! {
        <RadioGroup default_value="blue" class="w-fit">
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem value="blue" id="color-blue" class="border-blue-500 data-checked:border-blue-500 [&_[data-slot=radio-group-indicator]]:text-blue-500" />
                <FieldLabel html_for="color-blue">"Blue"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem value="green" id="color-green" class="border-green-500 data-checked:border-green-500 [&_[data-slot=radio-group-indicator]]:text-green-500" />
                <FieldLabel html_for="color-green">"Green"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem value="yellow" id="color-yellow" class="border-yellow-500 data-checked:border-yellow-500 [&_[data-slot=radio-group-indicator]]:text-yellow-500" />
                <FieldLabel html_for="color-yellow">"Yellow"</FieldLabel>
            </Field>
        </RadioGroup>
    }
}

#[component]
pub fn CRadioGroup6() -> impl IntoView {
    view! {
        <FieldSet class="w-full max-w-xs">
            <FieldLegend>"Battery Level"</FieldLegend>
            <FieldDescription>"Choose your preferred battery level."</FieldDescription>
            <RadioGroup default_value="medium">
                <Field orientation=FieldOrientation::Horizontal>
                    <RadioGroupItem value="high" id="battery-high" />
                    <FieldLabel html_for="battery-high">"High"</FieldLabel>
                </Field>
                <Field orientation=FieldOrientation::Horizontal>
                    <RadioGroupItem value="medium" id="battery-medium" />
                    <FieldLabel html_for="battery-medium">"Medium"</FieldLabel>
                </Field>
                <Field orientation=FieldOrientation::Horizontal>
                    <RadioGroupItem value="low" id="battery-low" />
                    <FieldLabel html_for="battery-low">"Low"</FieldLabel>
                </Field>
            </RadioGroup>
        </FieldSet>
    }
}

#[component]
pub fn CRadioGroup7() -> impl IntoView {
    view! {
        <RadioGroup default_value="plus" class="w-full max-w-xs">
            <FieldLabel html_for="plus-plan">
                <Field orientation=FieldOrientation::Horizontal>
                    <FieldContent>
                        <FieldTitle>"Plus"</FieldTitle>
                        <FieldDescription>"For individuals and small teams."</FieldDescription>
                    </FieldContent>
                    <RadioGroupItem value="plus" id="plus-plan" />
                </Field>
            </FieldLabel>
            <FieldLabel html_for="pro-plan">
                <Field orientation=FieldOrientation::Horizontal>
                    <FieldContent>
                        <FieldTitle>"Pro"</FieldTitle>
                        <FieldDescription>"For growing businesses."</FieldDescription>
                    </FieldContent>
                    <RadioGroupItem value="pro" id="pro-plan" />
                </Field>
            </FieldLabel>
        </RadioGroup>
    }
}

#[component]
pub fn CRadioGroup8() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs p-0">
            <RadioGroup default_value="standard">
                <FieldGroup class="gap-0">
                    <Field>
                        <FieldLabel class="px-4 py-3">
                            <RadioGroupItem value="standard" id="ship-standard" />
                            <FieldTitle>"Standard Shipping"</FieldTitle>
                        </FieldLabel>
                    </Field>
                    <Separator />
                    <Field>
                        <FieldLabel class="px-4 py-3">
                            <RadioGroupItem value="express" id="ship-express" />
                            <FieldTitle>"Express Shipping"</FieldTitle>
                        </FieldLabel>
                    </Field>
                    <Separator />
                    <Field>
                        <FieldLabel class="px-4 py-3">
                            <RadioGroupItem value="overnight" id="ship-overnight" />
                            <FieldTitle>"Overnight Shipping"</FieldTitle>
                        </FieldLabel>
                    </Field>
                </FieldGroup>
            </RadioGroup>
        </Card>
    }
}

#[component]
pub fn CRadioGroup9() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs p-0">
            <RadioGroup default_value="email">
                <FieldGroup class="gap-0">
                    <Field>
                        <FieldLabel class="justify-between px-4 py-3">
                            <FieldTitle class="flex items-center gap-2">
                                <Icon icon=lucide::MAIL_ICON decorative=false attr:aria-hidden="true" class="size-4 opacity-60" />
                                "Email"
                            </FieldTitle>
                            <RadioGroupItem value="email" id="contact-email" />
                        </FieldLabel>
                    </Field>
                    <Separator />
                    <Field>
                        <FieldLabel class="justify-between px-4 py-3">
                            <FieldTitle class="flex items-center gap-2">
                                <Icon icon=lucide::SMARTPHONE_ICON decorative=false attr:aria-hidden="true" class="size-4 opacity-60" />
                                "Phone"
                            </FieldTitle>
                            <RadioGroupItem value="phone" id="contact-phone" />
                        </FieldLabel>
                    </Field>
                    <Separator />
                    <Field>
                        <FieldLabel class="justify-between px-4 py-3">
                            <FieldTitle class="flex items-center gap-2">
                                <Icon icon=lucide::MESSAGE_CIRCLE_ICON decorative=false attr:aria-hidden="true" class="size-4 opacity-60" />
                                "Chat"
                            </FieldTitle>
                            <RadioGroupItem value="chat" id="contact-chat" />
                        </FieldLabel>
                    </Field>
                </FieldGroup>
            </RadioGroup>
        </Card>
    }
}

#[component]
pub fn CRadioGroup10() -> impl IntoView {
    view! {
        <Frame class="w-full max-w-xs" spacing=FrameSpacing::Sm>
            <FrameHeader>
                <FrameTitle>"Language"</FrameTitle>
            </FrameHeader>
            <FramePanel class="overflow-hidden p-0!">
                <RadioGroup default_value="en">
                    <FieldGroup class="gap-0">
                        <Field>
                            <FieldLabel class="p-3">
                                <RadioGroupItem value="en" id="lang-en" />
                                <FieldTitle>"English"</FieldTitle>
                            </FieldLabel>
                        </Field>
                        <Separator />
                        <Field>
                            <FieldLabel class="p-3">
                                <RadioGroupItem value="es" id="lang-es" />
                                <FieldTitle>"Spanish"</FieldTitle>
                            </FieldLabel>
                        </Field>
                        <Separator />
                        <Field>
                            <FieldLabel class="p-3">
                                <RadioGroupItem value="fr" id="lang-fr" />
                                <FieldTitle>"French"</FieldTitle>
                            </FieldLabel>
                        </Field>
                        <Separator />
                        <Field>
                            <FieldLabel class="p-3">
                                <RadioGroupItem value="de" id="lang-de" />
                                <FieldTitle>"German"</FieldTitle>
                            </FieldLabel>
                        </Field>
                    </FieldGroup>
                </RadioGroup>
            </FramePanel>
        </Frame>
    }
}

#[component]
pub fn CRadioGroup11() -> impl IntoView {
    view! {
        <RadioGroup default_value="payments" class="grid w-full max-w-xs grid-cols-2 gap-4">
            <FieldLabel html_for="payments" class="relative p-0!">
                <Field orientation=FieldOrientation::Horizontal>
                    <div class="absolute top-3 right-3">
                        <RadioGroupItem value="payments" id="payments" />
                    </div>
                    <FieldTitle class="flex flex-col items-start">
                        <div class="bg-background border-border rounded-2xl flex shrink-0 items-center justify-center border p-2 shadow-xs shadow-black/5">
                            <Icon icon=lucide::CIRCLE_DOLLAR_SIGN_ICON decorative=false attr:aria-hidden="true" class="size-4" />
                        </div>
                        <div class="flex flex-col items-start gap-0.5">
                            <span class="text-sm font-semibold">"Payments"</span>
                            <span class="text-muted-foreground text-xs">
                                "Receive payments from your customers"
                            </span>
                        </div>
                    </FieldTitle>
                </Field>
            </FieldLabel>
            <FieldLabel html_for="invoices" class="relative p-0!">
                <Field orientation=FieldOrientation::Horizontal>
                    <div class="absolute top-3 right-3">
                        <RadioGroupItem value="invoices" id="invoices" />
                    </div>
                    <FieldTitle class="flex flex-col items-start">
                        <div class="bg-background border-border rounded-2xl flex shrink-0 items-center justify-center border p-2 shadow-xs shadow-black/5">
                            <Icon icon=lucide::FILE_TEXT_ICON decorative=false attr:aria-hidden="true" class="size-4" />
                        </div>
                        <div class="flex flex-col items-start gap-0.5">
                            <span class="text-sm font-semibold">"Invoices"</span>
                            <span class="text-muted-foreground text-xs">
                                "Create and send invoices to your customers"
                            </span>
                        </div>
                    </FieldTitle>
                </Field>
            </FieldLabel>
            <FieldLabel html_for="billing" class="relative p-0!">
                <Field orientation=FieldOrientation::Horizontal>
                    <div class="absolute top-3 right-3">
                        <RadioGroupItem value="billing" id="billing" />
                    </div>
                    <FieldTitle class="flex flex-col items-start">
                        <div class="bg-background border-border rounded-2xl flex shrink-0 items-center justify-center border p-2 shadow-xs shadow-black/5">
                            <Icon icon=lucide::CREDIT_CARD_ICON decorative=false attr:aria-hidden="true" class="size-4" />
                        </div>
                        <div class="flex flex-col items-start gap-0.5">
                            <span class="text-sm font-semibold">"Billing"</span>
                            <span class="text-muted-foreground text-xs">
                                "Manage your billing and subscriptions"
                            </span>
                        </div>
                    </FieldTitle>
                </Field>
            </FieldLabel>
            <FieldLabel html_for="reports" class="relative p-0!">
                <Field orientation=FieldOrientation::Horizontal>
                    <div class="absolute top-3 right-3">
                        <RadioGroupItem value="reports" id="reports" />
                    </div>
                    <FieldTitle class="flex flex-col items-start">
                        <div class="bg-background border-border rounded-2xl flex shrink-0 items-center justify-center border p-2 shadow-xs shadow-black/5">
                            <Icon icon=lucide::CHART_NO_AXES_COLUMN_DECREASING_ICON decorative=false attr:aria-hidden="true" class="size-4" />
                        </div>
                        <div class="flex flex-col items-start gap-0.5">
                            <span class="text-sm font-semibold">"Reports"</span>
                            <span class="text-muted-foreground text-xs">
                                "View your reports and analytics"
                            </span>
                        </div>
                    </FieldTitle>
                </Field>
            </FieldLabel>
        </RadioGroup>
    }
}

#[component]
pub fn CRadioGroup12() -> impl IntoView {
    view! {
        <RadioGroup default_value="emma" class="w-full max-w-xs">
            <FieldLabel html_for="emma-wilson" class="p-0!">
                <Field orientation=FieldOrientation::Horizontal>
                    <FieldTitle class="flex items-center gap-2">
                        <Avatar>
                            <AvatarImage src="https://images.unsplash.com/photo-1494790108377-be9c29b29330?q=80&w=150&h=150&auto=format&fit=crop" alt="Emma Wilson" />
                            <AvatarFallback>"EW"</AvatarFallback>
                        </Avatar>
                        <div class="flex flex-col items-start">
                            <span class="text-sm font-semibold">"Emma Wilson"</span>
                            <span class="text-muted-foreground text-xs">"@emmawilson"</span>
                        </div>
                    </FieldTitle>
                    <RadioGroupItem value="emma" id="emma-wilson" />
                </Field>
            </FieldLabel>
            <FieldLabel html_for="john-doe" class="p-0!">
                <Field orientation=FieldOrientation::Horizontal>
                    <FieldTitle class="flex items-center gap-2">
                        <Avatar>
                            <AvatarImage src="https://images.unsplash.com/photo-1507003211169-0a1dd7228f2d?q=80&w=150&h=150&auto=format&fit=crop" alt="John Doe" />
                            <AvatarFallback>"JD"</AvatarFallback>
                        </Avatar>
                        <div class="flex flex-col items-start">
                            <span class="text-sm font-semibold">"John Doe"</span>
                            <span class="text-muted-foreground text-xs">"@johndoe"</span>
                        </div>
                    </FieldTitle>
                    <RadioGroupItem value="john" id="john-doe" />
                </Field>
            </FieldLabel>
        </RadioGroup>
    }
}

#[component]
pub fn CRadioGroup13() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <RadioGroup default_value="visa" class="flex flex-col gap-3">
                <FieldLabel html_for="pay-visa" class="relative p-0!">
                    <Field orientation=FieldOrientation::Horizontal>
                        <div class="absolute top-3 right-3">
                            <RadioGroupItem value="visa" id="pay-visa" />
                        </div>
                        <FieldTitle class="flex flex-col items-start gap-4!">
                            <div class="bg-background border-border flex size-10 items-center justify-center rounded-lg border p-1.5 shadow-xs shadow-black/5">
                                <svg viewBox="0 0 24 24" fill="none" class="size-full" inner_html={r##"<path d="M9.5 8L7 16H5L3 8H5L6.25 13.5L8 8H9.5ZM11 8H12.5V16H11V8ZM16.5 10.5C16.5 9.7 15.8 9.2 14.8 9.2C14 9.2 13.3 9.5 12.8 10L12 9C12.8 8.3 13.8 8 15 8C16.8 8 18 9 18 10.5C18 13.5 14 12.5 14 14.2C14 14.8 14.5 15 15.2 15C16 15 16.7 14.7 17.2 14.2L18 15.2C17.2 15.9 16.2 16.2 15 16.2C13.5 16.2 12.5 15.3 12.5 14C12.5 11.2 16.5 12 16.5 10.5ZM21 16H19.5L22 8H23.5L21 16Z" fill="#1A1F71" />"##} />
                            </div>
                            <div class="flex flex-col items-start gap-0.5">
                                <span class="text-sm font-medium">"Visa ending in 4242"</span>
                                <span class="text-muted-foreground text-xs">"Expires 12/26"</span>
                            </div>
                        </FieldTitle>
                    </Field>
                </FieldLabel>
                <FieldLabel html_for="pay-mc" class="relative p-0!">
                    <Field orientation=FieldOrientation::Horizontal>
                        <div class="absolute top-3 right-3">
                            <RadioGroupItem value="mastercard" id="pay-mc" />
                        </div>
                        <FieldTitle class="flex flex-col items-start gap-4!">
                            <div class="bg-background border-border rounded-2xl flex size-10 items-center justify-center border p-1.5 shadow-xs shadow-black/5">
                                <svg viewBox="0 0 24 24" fill="none" class="size-full" inner_html={r##"<circle cx="9" cy="12" r="5" fill="#EB001B" /><circle cx="15" cy="12" r="5" fill="#F79E1B" /><path d="M12 15.5C13.2 14.5 14 13.3 14 12C14 10.7 13.2 9.5 12 8.5C10.8 9.5 10 10.7 10 12C10 13.3 10.8 14.5 12 15.5Z" fill="#FF5F00" />"##} />
                            </div>
                            <div class="flex flex-col items-start gap-0.5">
                                <span class="text-sm font-medium">"Mastercard ending in 8888"</span>
                                <span class="text-muted-foreground text-xs">"Expires 09/25"</span>
                            </div>
                        </FieldTitle>
                    </Field>
                </FieldLabel>
                <FieldLabel html_for="pay-new" class="relative p-0!">
                    <Field orientation=FieldOrientation::Horizontal class="justify-center">
                        <RadioGroupItem value="new" id="pay-new" class="absolute top-3 right-3" />
                        <FieldTitle class="flex items-center gap-2">
                            <Icon icon=lucide::PLUS_ICON decorative=false attr:aria-hidden="true" class="size-4 opacity-60" />
                            "Add new payment method"
                        </FieldTitle>
                    </Field>
                </FieldLabel>
            </RadioGroup>
        </div>
    }
}

#[component]
pub fn CRadioGroup14() -> impl IntoView {
    view! {
        <RadioGroup default_value="public" class="w-full max-w-xs">
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem value="public" id="vis-public" />
                <div class="flex items-center gap-1.5">
                    <FieldLabel html_for="vis-public">"Public"</FieldLabel>
                    <TooltipProvider>
                        <Tooltip>
                            <TooltipTrigger class="text-muted-foreground">
                                <span>
                                    <Icon icon=lucide::HELP_CIRCLE_ICON decorative=false attr:aria-hidden="true" class="size-3.5" />
                                </span>
                            </TooltipTrigger>
                            <TooltipContent side=Side::Right>
                                "Anyone on the internet can see this."
                            </TooltipContent>
                        </Tooltip>
                    </TooltipProvider>
                </div>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem value="private" id="vis-private" />
                <div class="flex items-center gap-1.5">
                    <FieldLabel html_for="vis-private">"Private"</FieldLabel>
                    <Tooltip>
                        <TooltipTrigger class="text-muted-foreground">
                            <Icon icon=lucide::HELP_CIRCLE_ICON decorative=false attr:aria-hidden="true" class="size-3.5" />
                        </TooltipTrigger>
                        <TooltipContent side=Side::Right>
                            "Only you and collaborators can access this."
                        </TooltipContent>
                    </Tooltip>
                </div>
            </Field>
        </RadioGroup>
    }
}

#[component]
pub fn CRadioGroup15() -> impl IntoView {
    view! {
        <RadioGroup default_value="stable" class="w-fit">
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem value="stable" id="ch-stable" />
                <div class="flex items-center gap-2">
                    <FieldLabel html_for="ch-stable">"Stable"</FieldLabel>
                    <ShadcnBadge variant=ShadcnBadgeVariant::Secondary class="h-4.5 rounded-full px-1.5 text-[10px] tracking-wider uppercase">
                        "Recommended"
                    </ShadcnBadge>
                </div>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem value="beta" id="ch-beta" />
                <div class="flex items-center gap-2">
                    <FieldLabel html_for="ch-beta">"Beta"</FieldLabel>
                    <ShadcnBadge class="h-4.5 rounded-full px-1.5 text-[10px] tracking-wider uppercase">
                        "New"
                    </ShadcnBadge>
                </div>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem value="canary" id="ch-canary" />
                <FieldLabel html_for="ch-canary">"Canary"</FieldLabel>
            </Field>
        </RadioGroup>
    }
}

#[component]
pub fn CRadioGroup16() -> impl IntoView {
    view! {
        <RadioGroup default_value="viewer" class="mx-auto flex w-auto flex-wrap items-center gap-6">
            <Field orientation=FieldOrientation::Horizontal class="w-auto">
                <RadioGroupItem value="admin" id="role-admin" />
                <FieldLabel html_for="role-admin" class="cursor-pointer">"Admin"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal class="w-auto">
                <RadioGroupItem value="editor" id="role-editor" />
                <FieldLabel html_for="role-editor" class="cursor-pointer">"Editor"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal class="w-auto">
                <RadioGroupItem value="viewer" id="role-viewer" />
                <FieldLabel html_for="role-viewer" class="cursor-pointer">"Viewer"</FieldLabel>
            </Field>
        </RadioGroup>
    }
}

#[component]
pub fn CRadioGroup17() -> impl IntoView {
    view! {
        <RadioGroup default_value="pro" class="w-full max-w-xs">
            <FieldLabel html_for="free">
                <Field orientation=FieldOrientation::Horizontal>
                    <RadioGroupItem value="free" id="free" />
                    <FieldContent>
                        <FieldTitle class="flex items-center justify-between">
                            <span>"Free"</span>
                            <span class="text-sm font-semibold">
                                "$0"
                                {"/mo"}
                            </span>
                        </FieldTitle>
                        <FieldDescription>"For personal projects and experiments."</FieldDescription>
                    </FieldContent>
                </Field>
            </FieldLabel>
            <FieldLabel html_for="pro">
                <Field orientation=FieldOrientation::Horizontal>
                    <RadioGroupItem value="pro" id="pro" />
                    <FieldContent>
                        <FieldTitle class="flex items-center justify-between">
                            <span>"Pro"</span>
                            <span class="text-sm font-semibold">
                                "$19"
                                {"/mo"}
                            </span>
                        </FieldTitle>
                        <FieldDescription>"For professionals and small teams."</FieldDescription>
                    </FieldContent>
                </Field>
            </FieldLabel>
            <FieldLabel html_for="enterprise">
                <Field orientation=FieldOrientation::Horizontal>
                    <RadioGroupItem value="enterprise" id="enterprise" />
                    <FieldContent>
                        <FieldTitle class="flex items-center justify-between">
                            <span>"Enterprise"</span>
                            <span class="text-sm font-semibold">
                                "$49"
                                {"/mo"}
                            </span>
                        </FieldTitle>
                        <FieldDescription>"For organizations with advanced needs."</FieldDescription>
                    </FieldContent>
                </Field>
            </FieldLabel>
        </RadioGroup>
    }
}
