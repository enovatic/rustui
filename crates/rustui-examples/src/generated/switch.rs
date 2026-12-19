// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/switch (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CSwitch1() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Field orientation=FieldOrientation::Horizontal>
                <Switch id="switch-basic" />
                <FieldLabel html_for="switch-basic">"Airplane Mode"</FieldLabel>
            </Field>
        </div>
    }
}

#[component]
pub fn CSwitch2() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <FieldLabel html_for="switch-with-desc" class="w-full max-w-xs">
                <Field orientation=FieldOrientation::Horizontal>
                    <FieldContent>
                        <FieldTitle>"Share across devices"</FieldTitle>
                        <FieldDescription>
                            "Focus is shared across devices, and turns off when you leave the app."
                        </FieldDescription>
                    </FieldContent>
                    <Switch id="switch-with-desc" />
                </Field>
            </FieldLabel>
        </div>
    }
}

#[component]
pub fn CSwitch3() -> impl IntoView {
    view! {
        <div class="flex flex-col items-start justify-start gap-3">
            <div class="flex items-center gap-2">
                <Switch id="switch-disabled-unchecked" disabled=true />
                <Label html_for="switch-disabled-unchecked">"Disabled (Unchecked)"</Label>
            </div>
            <div class="flex items-center gap-2">
                <Switch id="switch-disabled-checked" default_checked=true disabled=true />
                <Label html_for="switch-disabled-checked">"Disabled (Checked)"</Label>
            </div>
        </div>
    }
}

#[component]
pub fn CSwitch4() -> impl IntoView {
    view! {
        <div class="flex flex-col items-start justify-start gap-3">
            <div class="flex items-center gap-2">
                <Switch id="switch-sm" size=SwitchSize::Sm />
                <Label html_for="switch-sm">"Small Switch"</Label>
            </div>
            <div class="flex items-center gap-2">
                <Switch id="switch-default" size=SwitchSize::Default />
                <Label html_for="switch-default">"Default Switch"</Label>
            </div>
        </div>
    }
}

#[component]
pub fn CSwitch5() -> impl IntoView {
    view! {
        <Field class="w-auto">
            <FieldLabel>"Notification Settings"</FieldLabel>
            <Field orientation=FieldOrientation::Horizontal>
                <Switch id="sg-email" default_checked=true />
                <FieldLabel html_for="sg-email">"Email notifications"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <Switch id="sg-sms" />
                <FieldLabel html_for="sg-sms">"SMS notifications"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <Switch id="sg-push" default_checked=true />
                <FieldLabel html_for="sg-push">"Push notifications"</FieldLabel>
            </Field>
        </Field>
    }
}

#[component]
pub fn CSwitch6() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs p-0">
            <FieldGroup class="gap-0">
                <Field>
                    <FieldLabel class="justify-between px-4 py-3">
                        <FieldTitle>"Push notifications"</FieldTitle>
                        <Switch default_checked=true />
                    </FieldLabel>
                </Field>
                <Separator />
                <Field>
                    <FieldLabel class="justify-between px-4 py-3">
                        <FieldTitle>"Email notifications"</FieldTitle>
                        <Switch />
                    </FieldLabel>
                </Field>
                <Separator />
                <Field>
                    <FieldLabel class="justify-between px-4 py-3">
                        <FieldTitle>"SMS notifications"</FieldTitle>
                        <Switch />
                    </FieldLabel>
                </Field>
            </FieldGroup>
        </Card>
    }
}

#[component]
pub fn CSwitch7() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs p-0">
            <FieldGroup class="gap-0">
                <Field>
                    <FieldLabel class="justify-between px-4 py-3">
                        <FieldTitle class="flex items-center gap-2">
                            <Icon icon=lucide::BELL_ICON decorative=false attr:aria-hidden="true" class="size-4 opacity-60" />
                            "Push notifications"
                        </FieldTitle>
                        <Switch default_checked=true />
                    </FieldLabel>
                </Field>
                <Separator />
                <Field>
                    <FieldLabel class="justify-between px-4 py-3">
                        <FieldTitle class="flex items-center gap-2">
                            <Icon icon=lucide::MAIL_ICON decorative=false attr:aria-hidden="true" class="size-4 opacity-60" />
                            "Email notifications"
                        </FieldTitle>
                        <Switch />
                    </FieldLabel>
                </Field>
                <Separator />
                <Field>
                    <FieldLabel class="justify-between px-4 py-3">
                        <FieldTitle class="flex items-center gap-2">
                            <Icon icon=lucide::SMARTPHONE_ICON decorative=false attr:aria-hidden="true" class="size-4 opacity-60" />
                            "SMS notifications"
                        </FieldTitle>
                        <Switch />
                    </FieldLabel>
                </Field>
            </FieldGroup>
        </Card>
    }
}

#[component]
pub fn CSwitch8() -> impl IntoView {
    view! {
        <Frame class="w-full max-w-xs" spacing=FrameSpacing::Sm>
            <FrameHeader>
                <FrameTitle>"Privacy Settings"</FrameTitle>
            </FrameHeader>
            <FramePanel class="overflow-hidden p-0!">
                <FieldGroup class="gap-0">
                    <Field>
                        <FieldLabel class="justify-between p-3">
                            <FieldTitle>"Profile visibility"</FieldTitle>
                            <Switch default_checked=true />
                        </FieldLabel>
                    </Field>
                    <Separator />
                    <Field>
                        <FieldLabel class="justify-between p-3">
                            <FieldTitle>"Show online status"</FieldTitle>
                            <Switch default_checked=true />
                        </FieldLabel>
                    </Field>
                    <Separator />
                    <Field>
                        <FieldLabel class="justify-between p-3">
                            <FieldTitle>"Allow data collection"</FieldTitle>
                            <Switch />
                        </FieldLabel>
                    </Field>
                </FieldGroup>
            </FramePanel>
        </Frame>
    }
}

#[component]
pub fn CSwitch9() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Field orientation=FieldOrientation::Horizontal>
                <Switch id="sw-tooltip" />
                <div class="flex items-center gap-1.5">
                    <FieldLabel html_for="sw-tooltip">"Two-factor authentication"</FieldLabel>
                    <Tooltip>
                        <TooltipTrigger class="text-muted-foreground">
                            <Icon icon=lucide::HELP_CIRCLE_ICON decorative=false attr:aria-hidden="true" class="size-3.5" />
                        </TooltipTrigger>
                        <TooltipContent side=Side::Right>
                            "Adds an extra layer of security by requiring a verification code on login."
                        </TooltipContent>
                    </Tooltip>
                </div>
            </Field>
        </div>
    }
}

#[component]
pub fn CSwitch10() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-4">
            <Field orientation=FieldOrientation::Horizontal>
                <Switch id="sw-badge-1" default_checked=true />
                <div class="flex items-center gap-2">
                    <FieldLabel html_for="sw-badge-1">"AI Copilot"</FieldLabel>
                    <ShadcnBadge class="h-4.5 rounded-full px-1.5 text-[10px] tracking-wider uppercase">
                        "New"
                    </ShadcnBadge>
                </div>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <Switch id="sw-badge-2" />
                <div class="flex items-center gap-2">
                    <FieldLabel html_for="sw-badge-2">"Smart suggestions"</FieldLabel>
                    <ShadcnBadge variant=ShadcnBadgeVariant::Secondary class="h-4.5 rounded-full px-1.5 text-[10px] tracking-wider uppercase">
                        "Beta"
                    </ShadcnBadge>
                </div>
            </Field>
        </div>
    }
}

#[component]
pub fn CSwitch11() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-4">
            <Field orientation=FieldOrientation::Horizontal class="w-auto">
                <Switch id="sw-blue" default_checked=true class="data-checked:bg-blue-500" />
                <FieldLabel html_for="sw-blue">"Blue"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal class="w-auto">
                <Switch id="sw-green" default_checked=true class="data-checked:bg-green-500" />
                <FieldLabel html_for="sw-green">"Green"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal class="w-auto">
                <Switch id="sw-yellow" default_checked=true class="data-checked:bg-yellow-500" />
                <FieldLabel html_for="sw-yellow">"Yellow"</FieldLabel>
            </Field>
        </div>
    }
}

#[component]
pub fn CSwitch12() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <FieldLabel html_for="sw-danger">
                <Field orientation=FieldOrientation::Horizontal>
                    <FieldContent>
                        <FieldTitle class="text-destructive">"Delete all data on sign out"</FieldTitle>
                        <FieldDescription>
                            "When enabled, all local data will be permanently removed when you sign out. This action cannot be undone."
                        </FieldDescription>
                    </FieldContent>
                    <Switch id="sw-danger" class="data-checked:bg-destructive" />
                </Field>
            </FieldLabel>
        </div>
    }
}

#[component]
pub fn CSwitch13() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <p class="mb-3 text-sm font-medium">"Editor Preferences"</p>
            <Separator />
            <div class="flex flex-col">
                <label for="auto-save" class="flex cursor-pointer items-center justify-between border-b py-3 last:border-b-0">
                    <div class="flex flex-col gap-0.5">
                        <span class="text-sm font-medium">"Auto-save"</span>
                        <span class="text-muted-foreground text-xs">"Save changes automatically"</span>
                    </div>
                    <Switch id="auto-save" default_checked=true size=SwitchSize::Sm />
                </label>
                <label for="spell-check" class="flex cursor-pointer items-center justify-between border-b py-3 last:border-b-0">
                    <div class="flex flex-col gap-0.5">
                        <span class="text-sm font-medium">"Spell check"</span>
                        <span class="text-muted-foreground text-xs">"Highlight spelling errors"</span>
                    </div>
                    <Switch id="spell-check" default_checked=true size=SwitchSize::Sm />
                </label>
                <label for="line-numbers" class="flex cursor-pointer items-center justify-between border-b py-3 last:border-b-0">
                    <div class="flex flex-col gap-0.5">
                        <span class="text-sm font-medium">"Line numbers"</span>
                        <span class="text-muted-foreground text-xs">"Show line numbers in editor"</span>
                    </div>
                    <Switch id="line-numbers" default_checked=false size=SwitchSize::Sm />
                </label>
            </div>
        </div>
    }
}

#[component]
pub fn CSwitch14() -> impl IntoView {
    view! {
        <FieldGroup class="grid w-full max-w-md grid-cols-2 gap-4">
            <FieldLabel html_for="feat-analytics" class="p-0!">
                <Field orientation=FieldOrientation::Horizontal>
                    <FieldContent>
                        <FieldTitle class="flex items-start gap-2">
                            <div class="bg-background border-border flex shrink-0 items-center justify-center rounded-md border p-1.5 shadow-xs shadow-black/5">
                                <Icon icon=lucide::BAR_CHART3_ICON decorative=false attr:aria-hidden="true" class="size-4" />
                            </div>
                            <div class="flex flex-col items-start gap-0.5">
                                <span class="text-sm font-semibold">"Analytics"</span>
                                <span class="text-muted-foreground text-xs">
                                    "Track page views and user interactions"
                                </span>
                            </div>
                        </FieldTitle>
                    </FieldContent>
                    <Switch id="feat-analytics" default_checked=true size=SwitchSize::Sm />
                </Field>
            </FieldLabel>
            <FieldLabel html_for="feat-logging" class="p-0!">
                <Field orientation=FieldOrientation::Horizontal>
                    <FieldContent>
                        <FieldTitle class="flex items-start gap-2">
                            <div class="bg-background border-border flex shrink-0 items-center justify-center rounded-md border p-1.5 shadow-xs shadow-black/5">
                                <Icon icon=lucide::BUG_ICON decorative=false attr:aria-hidden="true" class="size-4" />
                            </div>
                            <div class="flex flex-col items-start gap-0.5">
                                <span class="text-sm font-semibold">"Error Logging"</span>
                                <span class="text-muted-foreground text-xs">
                                    "Capture and report runtime errors"
                                </span>
                            </div>
                        </FieldTitle>
                    </FieldContent>
                    <Switch id="feat-logging" default_checked=true size=SwitchSize::Sm />
                </Field>
            </FieldLabel>
            <FieldLabel html_for="feat-cdn" class="p-0!">
                <Field orientation=FieldOrientation::Horizontal>
                    <FieldContent>
                        <FieldTitle class="flex items-start gap-2">
                            <div class="bg-background border-border flex shrink-0 items-center justify-center rounded-md border p-1.5 shadow-xs shadow-black/5">
                                <Icon icon=lucide::GLOBE_ICON decorative=false attr:aria-hidden="true" class="size-4" />
                            </div>
                            <div class="flex flex-col items-start gap-0.5">
                                <span class="text-sm font-semibold">"CDN Caching"</span>
                                <span class="text-muted-foreground text-xs">
                                    "Serve static assets from edge network"
                                </span>
                            </div>
                        </FieldTitle>
                    </FieldContent>
                    <Switch id="feat-cdn" default_checked=false size=SwitchSize::Sm />
                </Field>
            </FieldLabel>
            <FieldLabel html_for="feat-backup" class="p-0!">
                <Field orientation=FieldOrientation::Horizontal>
                    <FieldContent>
                        <FieldTitle class="flex items-start gap-2">
                            <div class="bg-background border-border flex shrink-0 items-center justify-center rounded-md border p-1.5 shadow-xs shadow-black/5">
                                <Icon icon=lucide::DATABASE_ICON decorative=false attr:aria-hidden="true" class="size-4" />
                            </div>
                            <div class="flex flex-col items-start gap-0.5">
                                <span class="text-sm font-semibold">"Auto Backup"</span>
                                <span class="text-muted-foreground text-xs">
                                    "Daily snapshots of your database"
                                </span>
                            </div>
                        </FieldTitle>
                    </FieldContent>
                    <Switch id="feat-backup" default_checked=false size=SwitchSize::Sm />
                </Field>
            </FieldLabel>
        </FieldGroup>
    }
}
