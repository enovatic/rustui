// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/checkbox (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CCheckbox1() -> impl IntoView {
    view! {
        <Field orientation=FieldOrientation::Horizontal class="w-auto">
            <Checkbox id="terms" />
            <FieldLabel html_for="terms">"Basic checkbox"</FieldLabel>
        </Field>
    }
}

#[component]
pub fn CCheckbox2() -> impl IntoView {
    view! {
        <Field orientation=FieldOrientation::Horizontal attr:data-disabled="true" class="w-auto">
            <Checkbox id="disabled-2" disabled=true default_checked=true />
            <FieldLabel html_for="disabled-2">"Disabled checkbox"</FieldLabel>
        </Field>
    }
}

#[component]
pub fn CCheckbox3() -> impl IntoView {
    view! {
        <Field orientation=FieldOrientation::Horizontal class="w-auto" attr:data-invalid="true">
            <Checkbox id="invalid" attr:aria-invalid="true" />
            <FieldLabel html_for="invalid">"Invalid checkbox"</FieldLabel>
        </Field>
    }
}

#[component]
pub fn CCheckbox4() -> impl IntoView {
    view! {
        <Field orientation=FieldOrientation::Horizontal class="w-auto">
            <Checkbox id="indeterminate" indeterminate=true />
            <FieldLabel html_for="indeterminate">"Indeterminate state"</FieldLabel>
        </Field>
    }
}

#[component]
pub fn CCheckbox5() -> impl IntoView {
    view! {
        <Field orientation=FieldOrientation::Horizontal class="w-auto max-w-xs">
            <Checkbox id="terms-2" default_checked=true />
            <FieldContent>
                <FieldLabel html_for="terms-2">"Accept terms and conditions"</FieldLabel>
                <FieldDescription>
                    "This checkbox is used to accept the terms and conditions."
                </FieldDescription>
            </FieldContent>
        </Field>
    }
}

#[component]
pub fn CCheckbox6() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-4">
            <Field orientation=FieldOrientation::Horizontal class="w-auto">
                <Checkbox id="color-1" default_checked=true class="data-checked:border-blue-500 data-checked:bg-blue-500 dark:data-checked:border-blue-500 dark:data-checked:bg-blue-500" />
                <FieldLabel html_for="color-1">"Blue checkbox"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal class="w-auto">
                <Checkbox id="color-2" default_checked=true class="data-checked:border-green-500 data-checked:bg-green-500 dark:data-checked:border-green-500 dark:data-checked:bg-green-500" />
                <FieldLabel html_for="color-2">"Green checkbox"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal class="w-auto">
                <Checkbox id="color-3" default_checked=true class="data-checked:border-yellow-500 data-checked:bg-yellow-500 dark:data-checked:border-yellow-500 dark:data-checked:bg-yellow-500" />
                <FieldLabel html_for="color-3">"Yellow checkbox"</FieldLabel>
            </Field>
        </div>
    }
}

#[component]
pub fn CCheckbox7() -> impl IntoView {
    view! {
        <Field orientation=FieldOrientation::Horizontal class="relative w-auto">
            <Checkbox id="circle" class="rounded-full" default_checked=true />
            <FieldLabel html_for="circle" class="peer-data-checked:text-muted-foreground relative transition-colors after:absolute after:inset-x-0 after:top-1/2 after:h-px after:-translate-y-1/2 after:scale-x-0 after:bg-current after:transition-transform peer-data-checked:after:scale-x-100">
                "Circle checkbox"
            </FieldLabel>
        </Field>
    }
}

#[component]
pub fn CCheckbox8() -> impl IntoView {
    view! {
        <Field class="w-auto">
            <FieldLabel>"Notification Settings"</FieldLabel>
            <Field orientation=FieldOrientation::Horizontal>
                <Checkbox id="group-1" default_checked=true />
                <FieldLabel html_for="group-1">"Email notifications"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <Checkbox id="group-2" />
                <FieldLabel html_for="group-2">"SMS notifications"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <Checkbox id="group-3" default_checked=true />
                <FieldLabel html_for="group-3">"Push notifications"</FieldLabel>
            </Field>
        </Field>
    }
}

#[component]
pub fn CCheckbox9() -> impl IntoView {
    view! {
        <FieldGroup class="max-w-xs">
            <FieldLabel>
                <Field orientation=FieldOrientation::Horizontal>
                    <Checkbox default_checked=true />
                    <FieldContent>
                        <FieldTitle>"Enable notifications"</FieldTitle>
                        <FieldDescription>
                            "You can enable or disable notifications at any time."
                        </FieldDescription>
                    </FieldContent>
                </Field>
            </FieldLabel>
        </FieldGroup>
    }
}

#[component]
pub fn CCheckbox10() -> impl IntoView {
    view! {
        <Frame class="w-full max-w-xs" spacing=FrameSpacing::Sm>
            <FrameHeader>
                <FrameTitle>"Notification Settings"</FrameTitle>
            </FrameHeader>
            <FramePanel class="overflow-hidden p-0!">
                <FieldGroup class="gap-0">
                    <Field>
                        <FieldLabel class="p-3">
                            <Checkbox default_checked=true />
                            <FieldTitle>"Push notifications"</FieldTitle>
                        </FieldLabel>
                    </Field>
                    <Separator />
                    <Field>
                        <FieldLabel class="p-3">
                            <Checkbox />
                            <FieldTitle>"Email notifications"</FieldTitle>
                        </FieldLabel>
                    </Field>
                    <Separator />
                    <Field>
                        <FieldLabel class="p-3">
                            <Checkbox />
                            <FieldTitle>"SMS notifications"</FieldTitle>
                        </FieldLabel>
                    </Field>
                </FieldGroup>
            </FramePanel>
        </Frame>
    }
}

#[component]
pub fn CCheckbox11() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs p-0">
            <FieldGroup class="gap-0">
                <Field>
                    <FieldLabel class="px-4 py-3">
                        <Checkbox default_checked=true />
                        <FieldTitle>"Push notifications"</FieldTitle>
                    </FieldLabel>
                </Field>
                <Separator />
                <Field>
                    <FieldLabel class="px-4 py-3">
                        <Checkbox />
                        <FieldTitle>"Email notifications"</FieldTitle>
                    </FieldLabel>
                </Field>
                <Separator />
                <Field>
                    <FieldLabel class="px-4 py-3">
                        <Checkbox />
                        <FieldTitle>"SMS notifications"</FieldTitle>
                    </FieldLabel>
                </Field>
            </FieldGroup>
        </Card>
    }
}

#[component]
pub fn CCheckbox12() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs p-0">
            <FieldGroup class="gap-0">
                <Field>
                    <FieldLabel class="justify-between px-4 py-3">
                        <FieldTitle class="flex items-center gap-2">
                            <Icon icon=lucide::LAPTOP_ICON decorative=false attr:aria-hidden="true" class="size-4 opacity-60" />
                            "Push notifications"
                        </FieldTitle>
                        <Checkbox default_checked=true />
                    </FieldLabel>
                </Field>
                <Separator />
                <Field>
                    <FieldLabel class="justify-between px-4 py-3">
                        <FieldTitle class="flex items-center gap-2">
                            <Icon icon=lucide::MAIL_ICON decorative=false attr:aria-hidden="true" class="size-4 opacity-60" />
                            "Email notifications"
                        </FieldTitle>
                        <Checkbox />
                    </FieldLabel>
                </Field>
                <Separator />
                <Field>
                    <FieldLabel class="justify-between px-4 py-3">
                        <FieldTitle class="flex items-center gap-2">
                            <Icon icon=lucide::SMARTPHONE_ICON decorative=false attr:aria-hidden="true" class="size-4 opacity-60" />
                            "SMS notifications"
                        </FieldTitle>
                        <Checkbox />
                    </FieldLabel>
                </Field>
            </FieldGroup>
        </Card>
    }
}

#[component]
pub fn CCheckbox13() -> impl IntoView {
    view! {
        <FieldGroup class="w-full max-w-xs flex-row gap-4">
            <FieldLabel class="relative p-0">
                <Field orientation=FieldOrientation::Horizontal>
                    <Checkbox default_checked=true class="absolute -top-2 -right-2 size-5 rounded-full border-none shadow-none" />
                    <FieldTitle class="justify-center">"Billings"</FieldTitle>
                </Field>
            </FieldLabel>
            <FieldLabel class="relative p-0">
                <Field orientation=FieldOrientation::Horizontal class="justify-center">
                    <Checkbox class="absolute -top-2 -right-2 size-5 rounded-full border-none shadow-none" />
                    <FieldTitle class="justify-center">"Payments"</FieldTitle>
                </Field>
            </FieldLabel>
            <FieldLabel class="relative p-0">
                <Field orientation=FieldOrientation::Horizontal class="justify-center">
                    <Checkbox class="absolute -top-2 -right-2 size-5 rounded-full border-none shadow-none" />
                    <FieldTitle class="justify-center">"Invoices"</FieldTitle>
                </Field>
            </FieldLabel>
        </FieldGroup>
    }
}

#[component]
pub fn CCheckbox14() -> impl IntoView {
    view! {
        <FieldGroup class="grid w-full max-w-xs grid-cols-2 gap-4">
            <FieldLabel class="relative p-0">
                <Field orientation=FieldOrientation::Horizontal>
                    <Checkbox default_checked=true class="absolute top-3 right-3 size-5 rounded-full" />
                    <FieldTitle class="flex flex-col items-start">
                        <div class="bg-background border-border rounded-2xl flex shrink-0 items-center justify-center border p-2 shadow-xs shadow-black/5">
                            <Icon icon=lucide::CIRCLE_DOLLAR_SIGN_ICON decorative=false attr:aria-hidden="true" class="size-4" />
                        </div>
                        <div class="flex flex-col items-start gap-0.5">
                            <span class="text-sm font-semibold">
                                " "
                                {"Payments"}
                                {" "}
                            </span>
                            <span class="text-muted-foreground text-xs">
                                " "
                                {"Receive payments from your customers"}
                                {" "}
                            </span>
                        </div>
                    </FieldTitle>
                </Field>
            </FieldLabel>
            <FieldLabel class="relative p-0">
                <Field orientation=FieldOrientation::Horizontal>
                    <Checkbox default_checked=false class="absolute top-3 right-3 size-5 rounded-full" />
                    <FieldTitle class="flex flex-col items-start">
                        <div class="bg-background border-border rounded-2xl flex shrink-0 items-center justify-center border p-2 shadow-xs shadow-black/5">
                            <Icon icon=lucide::FILE_TEXT_ICON decorative=false attr:aria-hidden="true" class="size-4" />
                        </div>
                        <div class="flex flex-col items-start gap-0.5">
                            <span class="text-sm font-semibold">
                                " "
                                {"Invoices"}
                                {" "}
                            </span>
                            <span class="text-muted-foreground text-xs">
                                " "
                                {"Create and send invoices to your customers"}
                                {" "}
                            </span>
                        </div>
                    </FieldTitle>
                </Field>
            </FieldLabel>
            <FieldLabel class="relative p-0">
                <Field orientation=FieldOrientation::Horizontal>
                    <Checkbox default_checked=false class="absolute top-3 right-3 size-5 rounded-full" />
                    <FieldTitle class="flex flex-col items-start">
                        <div class="bg-background border-border rounded-2xl flex shrink-0 items-center justify-center border p-2 shadow-xs shadow-black/5">
                            <Icon icon=lucide::CREDIT_CARD_ICON decorative=false attr:aria-hidden="true" class="size-4" />
                        </div>
                        <div class="flex flex-col items-start gap-0.5">
                            <span class="text-sm font-semibold">
                                " "
                                {"Billing"}
                                {" "}
                            </span>
                            <span class="text-muted-foreground text-xs">
                                " "
                                {"Manage your billing and subscriptions"}
                                {" "}
                            </span>
                        </div>
                    </FieldTitle>
                </Field>
            </FieldLabel>
            <FieldLabel class="relative p-0">
                <Field orientation=FieldOrientation::Horizontal>
                    <Checkbox default_checked=false class="absolute top-3 right-3 size-5 rounded-full" />
                    <FieldTitle class="flex flex-col items-start">
                        <div class="bg-background border-border rounded-2xl flex shrink-0 items-center justify-center border p-2 shadow-xs shadow-black/5">
                            <Icon icon=lucide::CHART_NO_AXES_COLUMN_DECREASING_ICON decorative=false attr:aria-hidden="true" class="size-4" />
                        </div>
                        <div class="flex flex-col items-start gap-0.5">
                            <span class="text-sm font-semibold">
                                " "
                                {"Reports"}
                                {" "}
                            </span>
                            <span class="text-muted-foreground text-xs">
                                " "
                                {"View your reports and analytics"}
                                {" "}
                            </span>
                        </div>
                    </FieldTitle>
                </Field>
            </FieldLabel>
        </FieldGroup>
    }
}

#[component]
pub fn CCheckbox15() -> impl IntoView {
    view! {
        <FieldGroup class="w-full max-w-xs">
            <FieldLabel class="relative p-0">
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
                    <Checkbox default_checked=true />
                </Field>
            </FieldLabel>
        </FieldGroup>
    }
}

#[component]
pub fn CCheckbox17() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <FieldLabel html_for="mastercard" class="relative p-0!">
                <Field orientation=FieldOrientation::Horizontal>
                    <Checkbox id="mastercard" default_checked=true class="absolute top-3 right-3 size-5 rounded-full" />
                    <FieldTitle class="flex flex-col items-start gap-4!">
                        <div class="bg-background border-border rounded-lg flex size-10 items-center justify-center border p-1.5 shadow-xs shadow-black/5">
                            <svg viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg" class="size-full" inner_html={r##"<circle cx="7" cy="12" r="7" fill="#EB001B" /><circle cx="17" cy="12" r="7" fill="#F79E1B" /><path d="M12 17.5C13.5 16.2 14.5 14.2 14.5 12C14.5 9.8 13.5 7.8 12 6.5C10.5 7.8 9.5 9.8 9.5 12C9.5 14.2 10.5 16.2 12 17.5Z" fill="#FF5F00" />"##} />
                        </div>
                        <div class="flex flex-col items-start gap-0.5">
                            <span class="text-sm font-medium">"Mastercard ending in 8888"</span>
                            <span class="text-muted-foreground text-xs">"Expires 09/25"</span>
                        </div>
                    </FieldTitle>
                </Field>
            </FieldLabel>
        </div>
    }
}

#[component]
pub fn CCheckbox18() -> impl IntoView {
    view! {
        <Field orientation=FieldOrientation::Horizontal class="w-auto">
            <Checkbox id="tooltip-checkbox" />
            <div class="flex items-center gap-1.5">
                <FieldLabel html_for="tooltip-checkbox">"Enable advanced analytics"</FieldLabel>
                <Tooltip>
                    <TooltipTrigger class="text-muted-foreground">
                        <Icon icon=lucide::HELP_CIRCLE_ICON decorative=false attr:aria-hidden="true" class="size-3.5" />
                    </TooltipTrigger>
                    <TooltipContent side=Side::Right>
                        "Advanced analytics provides deeper insights into user behavior and system performance."
                    </TooltipContent>
                </Tooltip>
            </div>
        </Field>
    }
}

#[component]
pub fn CCheckbox19() -> impl IntoView {
    view! {
        <Field class="w-auto">
            <Field orientation=FieldOrientation::Horizontal>
                <Checkbox id="checkbox-badge-1" />
                <div class="flex items-center gap-3">
                    <FieldLabel html_for="checkbox-badge-1">"AI-powered suggestions"</FieldLabel>
                    <Badge class="rounded-full uppercase" size=BadgeSize::Sm>"New"</Badge>
                </div>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <Checkbox id="checkbox-badge-2" />
                <div class="flex items-center gap-3">
                    <FieldLabel html_for="checkbox-badge-2">"Beta feature access"</FieldLabel>
                    <Badge variant=BadgeVariant::Secondary class="rounded-full uppercase" size=BadgeSize::Sm>
                        "Beta"
                    </Badge>
                </div>
            </Field>
        </Field>
    }
}

#[component]
pub fn CCheckbox20() -> impl IntoView {
    view! {
        <Field orientation=FieldOrientation::Horizontal class="w-auto">
            <Checkbox id="tooltip-checkbox" />
            <div class="flex items-center gap-1.5">
                <FieldLabel html_for="tooltip-checkbox">"Enable advanced analytics"</FieldLabel>
                <Tooltip>
                    <TooltipTrigger class="text-muted-foreground">
                        <Icon icon=lucide::HELP_CIRCLE_ICON decorative=false attr:aria-hidden="true" class="size-3.5" />
                    </TooltipTrigger>
                    <TooltipContent side=Side::Right>
                        "Advanced analytics provides deeper insights into user behavior and system performance."
                    </TooltipContent>
                </Tooltip>
            </div>
        </Field>
    }
}

#[component]
pub fn CCheckbox21() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center gap-6">
            <Field orientation=FieldOrientation::Horizontal class="w-auto">
                <Checkbox id="inline-1" default_checked=true />
                <FieldLabel html_for="inline-1" class="cursor-pointer">"Read"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal class="w-auto">
                <Checkbox id="inline-2" />
                <FieldLabel html_for="inline-2" class="cursor-pointer">"Write"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal class="w-auto">
                <Checkbox id="inline-4" default_checked=true />
                <FieldLabel html_for="inline-4" class="cursor-pointer">"Delete"</FieldLabel>
            </Field>
        </div>
    }
}

#[component]
pub fn CCheckbox22() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-4">
            <Field orientation=FieldOrientation::Horizontal class="w-auto">
                <Checkbox id="badge-1" default_checked=true />
                <div class="flex items-center gap-2">
                    <FieldLabel html_for="badge-1">"AI-powered suggestions"</FieldLabel>
                    <ShadcnBadge class="h-4.5 rounded-full px-1.5 text-[10px] tracking-wider uppercase">
                        "New"
                    </ShadcnBadge>
                </div>
            </Field>
            <Field orientation=FieldOrientation::Horizontal class="w-auto">
                <Checkbox id="badge-2" />
                <div class="flex items-center gap-2">
                    <FieldLabel html_for="badge-2">"Beta feature access"</FieldLabel>
                    <ShadcnBadge variant=ShadcnBadgeVariant::Secondary class="h-4.5 rounded-full px-1.5 text-[10px] tracking-wider uppercase">
                        "Beta"
                    </ShadcnBadge>
                </div>
            </Field>
        </div>
    }
}
