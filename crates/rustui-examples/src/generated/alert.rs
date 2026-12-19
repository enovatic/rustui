// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/alert (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAlert1() -> impl IntoView {
    view! {
        <Alert>
            <AlertTitle>"Alert!"</AlertTitle>
            <AlertDescription>"This is an alert with a title and description."</AlertDescription>
        </Alert>
    }
}

#[component]
pub fn CAlert2() -> impl IntoView {
    view! {
        <Alert>
            <Icon icon=lucide::CIRCLE_CHECK_ICON />
            <AlertTitle>"Alert!"</AlertTitle>
            <AlertDescription>"This is an alert with icon, title and description."</AlertDescription>
        </Alert>
    }
}

#[component]
pub fn CAlert3() -> impl IntoView {
    view! {
        <Alert>
            <Icon icon=lucide::SHIELD_CHECK_ICON />
            <AlertTitle>"Security Update"</AlertTitle>
            <AlertDescription>"Update your password and enable 2FA."</AlertDescription>
            <AlertAction>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Xs>"Dismiss"</Button>
                <Button size=ButtonSize::Xs>"Update"</Button>
            </AlertAction>
        </Alert>
    }
}

#[component]
pub fn CAlert4() -> impl IntoView {
    view! {
        <Alert variant=AlertVariant::Destructive>
            <Icon icon=lucide::CIRCLE_ALERT_ICON />
            <AlertTitle>"Payment Failed"</AlertTitle>
            <AlertDescription>
                <p>"Please check your payment details:"</p>
                <ul class="mt-1 list-inside list-disc space-y-0.5 text-sm">
                    <li>"Card number and expiry"</li>
                    <li>"Billing address"</li>
                    <li>"Available funds"</li>
                </ul>
            </AlertDescription>
        </Alert>
    }
}

#[component]
pub fn CAlert5() -> impl IntoView {
    view! {
        <Alert variant=AlertVariant::Info>
            <Icon icon=lucide::CIRCLE_ALERT_ICON />
            <AlertTitle>"Info! Something important"</AlertTitle>
            <AlertDescription>"This is an important message. Please read it carefully."</AlertDescription>
        </Alert>
    }
}

#[component]
pub fn CAlert6() -> impl IntoView {
    view! {
        <Alert variant=AlertVariant::Success>
            <Icon icon=lucide::CIRCLE_CHECK_ICON />
            <AlertTitle>"Success! All good"</AlertTitle>
            <AlertDescription>
                "Everything is working as expected. You can continue with your task."
            </AlertDescription>
        </Alert>
    }
}

#[component]
pub fn CAlert7() -> impl IntoView {
    view! {
        <Alert variant=AlertVariant::Warning>
            <Icon icon=lucide::ALERT_TRIANGLE_ICON />
            <AlertTitle>"Warning! Something is wrong"</AlertTitle>
            <AlertDescription>
                "Please check your settings. If the problem persists, contact support."
            </AlertDescription>
        </Alert>
    }
}

#[component]
pub fn CAlert8() -> impl IntoView {
    view! {
        <Alert variant=AlertVariant::Destructive>
            <Icon icon=lucide::CIRCLE_ALERT_ICON />
            <AlertTitle>"Error! Something went wrong"</AlertTitle>
            <AlertDescription>"Please try again. If the problem persists, contact support."</AlertDescription>
        </Alert>
    }
}

#[component]
pub fn CAlert9() -> impl IntoView {
    view! {
        <Alert variant=AlertVariant::Invert>
            <Icon icon=lucide::CIRCLE_ALERT_ICON class="text-success" />
            <AlertTitle>"Notification! All good"</AlertTitle>
            <AlertDescription>"This is a notification alert with a title and description."</AlertDescription>
        </Alert>
    }
}

#[component]
pub fn CAlert10() -> impl IntoView {
    view! {
        <Alert>
            <Icon icon=lucide::SHIELD_CHECK_ICON />
            <AlertTitle>"Update your password and enable 2FA."</AlertTitle>
            <AlertAction>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Xs>"Dismiss"</Button>
                <Button size=ButtonSize::Xs>"Update"</Button>
            </AlertAction>
        </Alert>
    }
}

#[component]
pub fn CAlert11() -> impl IntoView {
    view! {
        <Alert>
            <Icon icon=lucide::SHIELD_CHECK_ICON />
            <AlertDescription>"Update your password and enable 2FA."</AlertDescription>
            <AlertAction>
                <Button variant=ButtonVariant::Outline size=ButtonSize::Xs>"Dismiss"</Button>
                <Button size=ButtonSize::Xs>"Update"</Button>
            </AlertAction>
        </Alert>
    }
}

#[component]
pub fn CAlert12() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Frame>
                <FramePanel class="overflow-hidden p-0!">
                    <Alert class="border-0 shadow-none">
                        <Icon icon=lucide::INFO_ICON class="text-destructive" />
                        <AlertTitle>"System Update"</AlertTitle>
                        <AlertDescription>
                            "A new system update is available. Please restart your application to apply the changes."
                        </AlertDescription>
                    </Alert>
                </FramePanel>
            </Frame>
        </div>
    }
}

#[component]
pub fn CAlert13() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Frame stacked=true>
                <FramePanel class="p-0!">
                    <Alert variant=AlertVariant::Success class="rounded-none border-0 shadow-none">
                        <Icon icon=lucide::CIRCLE_CHECK_ICON />
                        <AlertTitle>"Deployment Successful"</AlertTitle>
                        <AlertDescription>
                            "Your application has been successfully deployed to the production environment."
                        </AlertDescription>
                    </Alert>
                </FramePanel>
                <FramePanel class="p-0!">
                    <Alert variant=AlertVariant::Warning class="rounded-none border-0 shadow-none">
                        <Icon icon=lucide::ALERT_TRIANGLE_ICON class="text-yellow-500" />
                        <AlertTitle>"Resource Limit Reached"</AlertTitle>
                        <AlertAction>
                            <Button size=ButtonSize::Xs>"Verify"</Button>
                        </AlertAction>
                        <AlertDescription>
                            "Your current plan has reached its resource limits. Consider upgrading to a higher tier."
                        </AlertDescription>
                    </Alert>
                </FramePanel>
            </Frame>
        </div>
    }
}

#[component]
pub fn CAlert14() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Frame>
                <FramePanel class="overflow-hidden p-0!">
                    <Alert class="border-0 shadow-none">
                        <Icon icon=lucide::SHIELD_CHECK_ICON class="text-emerald-500" />
                        <AlertTitle>"Security Update"</AlertTitle>
                        <AlertAction>
                            <Button variant=ButtonVariant::Outline size=ButtonSize::Xs>"Dismiss"</Button>
                            <Button size=ButtonSize::Xs>"Update"</Button>
                        </AlertAction>
                        <AlertDescription>
                            "Update your password and enable 2FA to improve your account security."
                        </AlertDescription>
                    </Alert>
                </FramePanel>
            </Frame>
        </div>
    }
}

#[component]
pub fn CAlert15() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Frame>
                <FramePanel class="overflow-hidden p-0!">
                    <Alert variant=AlertVariant::Invert class="border-0 shadow-none">
                        <Icon icon=lucide::ZAP_ICON class="text-yellow-500" />
                        <AlertTitle>"Pro Feature"</AlertTitle>
                        <AlertAction>
                            <Button variant=ButtonVariant::Outline size=ButtonSize::Xs class="bg-background/10 border-border/10">
                                "Dismiss"
                            </Button>
                            <Button size=ButtonSize::Xs class="border-blue-800 bg-blue-500 text-white hover:border-blue-900 hover:bg-blue-600">
                                "Upgrade"
                            </Button>
                        </AlertAction>
                        <AlertDescription>
                            "This feature is only available for Pro users. Upgrade your plan to get access."
                        </AlertDescription>
                    </Alert>
                </FramePanel>
            </Frame>
        </div>
    }
}

#[component]
pub fn CAlert16() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Frame>
                <FramePanel class="overflow-hidden p-0!">
                    <Alert variant=AlertVariant::Destructive class="bg-destructive/5 border-0 shadow-none">
                        <Icon icon=lucide::CREDIT_CARD_ICON />
                        <AlertTitle>"Subscription Expiring"</AlertTitle>
                        <AlertAction>
                            <Button size=ButtonSize::Xs variant=ButtonVariant::Destructive>
                                "Renew Now"
                            </Button>
                        </AlertAction>
                        <AlertDescription>
                            "Your annual subscription will expire in 3 days. Renew now to avoid service interruption and data loss."
                        </AlertDescription>
                    </Alert>
                </FramePanel>
            </Frame>
        </div>
    }
}

#[component]
pub fn CAlert17() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Frame stacked=true>
                <FramePanel class="overflow-hidden p-0!">
                    <Alert variant=AlertVariant::Success class="border-0 bg-transparent shadow-none">
                        <Icon icon=lucide::DATABASE_ICON />
                        <AlertTitle>"Database Connected"</AlertTitle>
                        <AlertDescription>
                            "All systems operational. Last sync: 2 minutes ago."
                        </AlertDescription>
                    </Alert>
                </FramePanel>
                <FramePanel class="overflow-hidden p-0!">
                    <Alert variant=AlertVariant::Warning class="border-0 bg-transparent shadow-none">
                        <Icon icon=lucide::GLOBE_ICON />
                        <AlertTitle>"API Latency Warning"</AlertTitle>
                        <AlertAction>
                            <Button size=ButtonSize::Xs variant=ButtonVariant::Outline class="h-7">
                                <Icon icon=lucide::REFRESH_CW_ICON class="mr-1 size-3" />
                                "Retry"
                            </Button>
                        </AlertAction>
                        <AlertDescription>
                            "Increased latency detected in US-East regions. Our engineers are investigating."
                        </AlertDescription>
                    </Alert>
                </FramePanel>
            </Frame>
        </div>
    }
}

#[component]
pub fn CAlert18() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Frame variant=FrameVariant::Ghost>
                <FramePanel class="overflow-hidden p-0!">
                    <Alert variant=AlertVariant::Info class="border-0 shadow-none">
                        <Icon icon=lucide::LIGHTBULB_ICON />
                        <AlertTitle>"New: Advanced Analytics"</AlertTitle>
                        <AlertAction>
                            <Button size=ButtonSize::Xs variant=ButtonVariant::Ghost class="text-muted-foreground hover:text-foreground -mt-1 -mr-2 size-7 p-0 hover:bg-transparent">
                                <Icon icon=lucide::XICON class="size-3.5" />
                            </Button>
                        </AlertAction>
                        <AlertDescription>
                            "We've just released a new dashboard for tracking your team's performance."
                            <Button variant=ButtonVariant::Link size=ButtonSize::Sm class="text-info h-auto p-0 underline">
                                "Explore features"
                            </Button>
                        </AlertDescription>
                    </Alert>
                </FramePanel>
            </Frame>
        </div>
    }
}

#[component]
pub fn CAlert19() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Frame>
                <FramePanel class="overflow-hidden p-0!">
                    <Alert class="grid-cols-[32px_1fr] gap-x-3 border-0 shadow-none">
                        <Avatar class="size-8 border">
                            <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                            <AvatarFallback>"AJ"</AvatarFallback>
                        </Avatar>
                        <AlertTitle class="flex items-center gap-2">
                            <span class="truncate">"Alex Johnson"</span>
                            <span class="text-muted-foreground truncate font-normal">
                                "sent you a message"
                            </span>
                        </AlertTitle>
                        <AlertAction>
                            <Button size=ButtonSize::Xs variant=ButtonVariant::Outline>"View"</Button>
                            <Button size=ButtonSize::Xs>"Reply"</Button>
                        </AlertAction>
                        <AlertDescription class="line-clamp-1">
                            r#""Hey! I've finished the draft for the new design system. Let me know what you think when you have a moment.""#
                        </AlertDescription>
                    </Alert>
                </FramePanel>
            </Frame>
        </div>
    }
}

#[component]
pub fn CAlert20() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Frame>
                <FramePanel class="overflow-hidden p-0!">
                    <Alert variant=AlertVariant::Invert class="grid-cols-[32px_1fr] gap-x-3 border-0 shadow-none">
                        <Avatar class="border-border/10 size-8 border">
                            <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                            <AvatarFallback>"SC"</AvatarFallback>
                        </Avatar>
                        <AlertTitle class="flex items-center gap-2">
                            <span class="truncate">"Sarah Chen"</span>
                            <span class="text-invert-foreground/60 truncate font-normal">
                                "mentioned you in a comment"
                            </span>
                        </AlertTitle>
                        <AlertAction>
                            <Button variant=ButtonVariant::Outline size=ButtonSize::Xs class="bg-background/10 border-border/10">
                                "Dismiss"
                            </Button>
                            <Button size=ButtonSize::Xs class="border-blue-800 bg-blue-500 text-white hover:border-blue-900 hover:bg-blue-600">
                                "View"
                            </Button>
                        </AlertAction>
                        <AlertDescription class="text-invert-foreground/70 line-clamp-1">
                            r#""Great work on the user profile layout! I've added some suggestions for the avatar spacing.""#
                        </AlertDescription>
                    </Alert>
                </FramePanel>
            </Frame>
        </div>
    }
}
