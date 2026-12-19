// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/accordion (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CAccordion1() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Accordion multiple=false default_value=["item-1"]>
                <AccordionItem value="item-1">
                    <AccordionTrigger>"Is it accessible ?"</AccordionTrigger>
                    <AccordionContent>"Yes. It adheres to the WAI-ARIA design pattern."</AccordionContent>
                </AccordionItem>
                <AccordionItem value="item-2">
                    <AccordionTrigger>"Is it styled?"</AccordionTrigger>
                    <AccordionContent>
                        "Yes. It comes with default styles that matches the other components' aesthetic."
                    </AccordionContent>
                </AccordionItem>
                <AccordionItem value="item-3">
                    <AccordionTrigger>"Is it animated?"</AccordionTrigger>
                    <AccordionContent>
                        "Yes. It's animated by default, but you can disable it if you prefer."
                    </AccordionContent>
                </AccordionItem>
            </Accordion>
        </div>
    }
}

#[component]
pub fn CAccordion2() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Accordion multiple=true default_value=["security"]>
                <AccordionItem value="security">
                    <AccordionTrigger class="hover:no-underline *:data-[slot=accordion-trigger-icon]:hidden">
                        <span>"Data Security"</span>
                        <Icon icon=lucide::PLUS_ICON class="text-muted-foreground ml-auto size-3.5 shrink-0 transition-transform duration-200 group-aria-expanded/accordion-trigger:hidden" />
                        <Icon icon=lucide::MINUS_ICON class="text-muted-foreground ml-auto hidden size-3.5 shrink-0 transition-transform duration-200 group-aria-expanded/accordion-trigger:inline" />
                    </AccordionTrigger>
                    <AccordionContent>
                        "We use industry-standard AES-256 encryption to protect your sensitive information at rest and in transit."
                    </AccordionContent>
                </AccordionItem>
                <AccordionItem value="integration">
                    <AccordionTrigger class="hover:no-underline *:data-[slot=accordion-trigger-icon]:hidden">
                        <span>"API Integration"</span>
                        <Icon icon=lucide::PLUS_ICON class="text-muted-foreground ml-auto size-3.5 shrink-0 transition-transform duration-200 group-aria-expanded/accordion-trigger:hidden" />
                        <Icon icon=lucide::MINUS_ICON class="text-muted-foreground ml-auto hidden size-3.5 shrink-0 transition-transform duration-200 group-aria-expanded/accordion-trigger:inline" />
                    </AccordionTrigger>
                    <AccordionContent>
                        "Seamlessly connect with your favorite tools using our robust REST API and pre-built connectors."
                    </AccordionContent>
                </AccordionItem>
                <AccordionItem value="collaboration">
                    <AccordionTrigger class="hover:no-underline *:data-[slot=accordion-trigger-icon]:hidden">
                        <span>"Team Collaboration"</span>
                        <Icon icon=lucide::PLUS_ICON class="text-muted-foreground ml-auto size-3.5 shrink-0 transition-transform duration-200 group-aria-expanded/accordion-trigger:hidden" />
                        <Icon icon=lucide::MINUS_ICON class="text-muted-foreground ml-auto hidden size-3.5 shrink-0 transition-transform duration-200 group-aria-expanded/accordion-trigger:inline" />
                    </AccordionTrigger>
                    <AccordionContent>
                        "Invite team members, assign roles, and work together in real-time on shared projects and documents."
                    </AccordionContent>
                </AccordionItem>
            </Accordion>
        </div>
    }
}

#[component]
pub fn CAccordion3() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Accordion multiple=false default_value=["billing"] class="space-y-2 border-0">
                <AccordionItem value="billing" class="border-border rounded-lg border px-3 not-last:border-b">
                    <AccordionTrigger class="items-center py-3 font-medium hover:no-underline">
                        "How does billing work?"
                    </AccordionTrigger>
                    <AccordionContent class="text-muted-foreground pt-0 pb-4">
                        "We offer monthly and annual subscription plans. Billing is charged at the beginning of each cycle, and you can cancel anytime. All plans include automatic backups, 24/7 support, and unlimited team members. There are no hidden fees or setup costs."
                    </AccordionContent>
                </AccordionItem>
                <AccordionItem value="security" class="border-border rounded-lg border px-3 not-last:border-b">
                    <AccordionTrigger class="items-center py-3 font-medium hover:no-underline">
                        "Is my data secure?"
                    </AccordionTrigger>
                    <AccordionContent class="text-muted-foreground pt-0 pb-4">
                        "Yes. We use end-to-end encryption, SOC 2 Type II compliance, and regular third-party security audits. All data is encrypted at rest and in transit using industry-standard protocols. We also offer optional two-factor authentication and single sign-on for enterprise customers."
                    </AccordionContent>
                </AccordionItem>
                <AccordionItem value="integration" class="border-border rounded-lg border px-3 not-last:border-b">
                    <AccordionTrigger class="items-center py-3 font-medium hover:no-underline">
                        "What integrations do you support?"
                    </AccordionTrigger>
                    <AccordionContent class="text-muted-foreground pt-0 pb-4">
                        <p>
                            "We integrate with 500+ popular tools including Slack, Zapier, Salesforce, HubSpot, and more. You can also build custom integrations using our REST API and webhooks."
                            {" "}
                        </p>
                        <p>"Our API documentation includes code examples in 10+ programming languages."</p>
                    </AccordionContent>
                </AccordionItem>
            </Accordion>
        </div>
    }
}

#[component]
pub fn CAccordion4() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Card>
                <CardHeader>
                    <CardTitle>"Subscription & Billing"</CardTitle>
                    <CardDescription>
                        "Common questions about your account, plans, and payments"
                    </CardDescription>
                </CardHeader>
                <CardContent>
                    <Accordion multiple=true default_value=["plans"]>
                        <AccordionItem value="plans">
                            <AccordionTrigger>"What subscription plans do you offer?"</AccordionTrigger>
                            <AccordionContent>
                                <p>
                                    <a href="#" class="text-primary hover:underline">
                                        "Annual billing is available"
                                    </a>
                                    " "
                                    {"with a 20% discount. All plans include a 14-day free trial with no credit card required."}
                                </p>
                                <Button size=ButtonSize::Sm class="mt-4">
                                    "View plans"
                                    <Icon icon=lucide::ARROW_UP_RIGHT_ICON class="size-4" />
                                </Button>
                            </AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="billing">
                            <AccordionTrigger>"How does billing work?"</AccordionTrigger>
                            <AccordionContent>
                                <p>
                                    "Billing occurs automatically at the start of each billing cycle. We accept all major credit cards, PayPal, and ACH transfers for enterprise customers."
                                </p>
                            </AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="security">
                            <AccordionTrigger>"Is my data secure?"</AccordionTrigger>
                            <AccordionContent>
                                <p>
                                    "We take security seriously. All data is encrypted at rest using AES-256 and in transit via TLS 1.3. We perform regular third-party security audits and maintain SOC 2 Type II compliance."
                                </p>
                                <p>
                                    "You can also enable multi-factor authentication (MFA) and single sign-on (SSO) for additional security."
                                </p>
                            </AccordionContent>
                        </AccordionItem>
                    </Accordion>
                </CardContent>
            </Card>
        </div>
    }
}

#[component]
pub fn CAccordion5() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Accordion multiple=false default_value=["item-1"] class="border-border rounded-lg overflow-hidden border">
                <AccordionItem value="item-1" disabled=false class="data-open:bg-muted/50 **:data-[slot=accordion-content]:p-0!">
                    <AccordionTrigger class="px-4 py-4 hover:no-underline">
                        "Can I access my account history?"
                    </AccordionTrigger>
                    <AccordionContent class="px-4! pt-0 pb-4">
                        "Yes, you can view your complete account history including all transactions, plan changes, and support tickets in the Account History section of your dashboard."
                    </AccordionContent>
                </AccordionItem>
                <AccordionItem value="item-2" disabled=true class="data-open:bg-muted/50 **:data-[slot=accordion-content]:p-0!">
                    <AccordionTrigger class="px-4 py-4 hover:no-underline">
                        "Premium feature information (Locked)"
                    </AccordionTrigger>
                    <AccordionContent class="px-4! pt-0 pb-4">
                        "This section contains information about premium features. Upgrade your plan to access this content."
                    </AccordionContent>
                </AccordionItem>
                <AccordionItem value="item-3" disabled=false class="data-open:bg-muted/50 **:data-[slot=accordion-content]:p-0!">
                    <AccordionTrigger class="px-4 py-4 hover:no-underline">
                        "How do I update my email address?"
                    </AccordionTrigger>
                    <AccordionContent class="px-4! pt-0 pb-4">
                        "You can update your email address in your account settings. You'll receive a verification email at your new address to confirm the change."
                    </AccordionContent>
                </AccordionItem>
            </Accordion>
        </div>
    }
}

#[component]
pub fn CAccordion6() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Accordion multiple=false default_value=["account"] class="space-y-3 border-0">
                <AccordionItem value="account" class="border-border bg-card rounded-lg border px-2 **:data-[slot=accordion-content]:p-0!">
                    <AccordionTrigger class="items-center px-1 py-3 font-semibold hover:no-underline">
                        <div class="flex items-center gap-3">
                            <div class="bg-muted rounded-lg flex size-8 items-center justify-center">
                                <Icon icon=lucide::SETTINGS_ICON class="text-muted-foreground size-4" />
                            </div>
                            <span>"Account Settings"</span>
                            <Badge variant=BadgeVariant::SuccessLight>"New"</Badge>
                        </div>
                    </AccordionTrigger>
                    <AccordionContent class="text-muted-foreground px-2 pt-0 pb-4 leading-relaxed">
                        <div class="pl-11">
                            "Manage your account preferences, security settings, and personal information. You can also configure two-factor authentication here."
                        </div>
                    </AccordionContent>
                </AccordionItem>
                <AccordionItem value="privacy" class="border-border bg-card rounded-lg border px-2 **:data-[slot=accordion-content]:p-0!">
                    <AccordionTrigger class="items-center px-1 py-3 font-semibold hover:no-underline">
                        <div class="flex items-center gap-3">
                            <div class="bg-muted rounded-lg flex size-8 items-center justify-center">
                                <Icon icon=lucide::LOCK_ICON class="text-muted-foreground size-4" />
                            </div>
                            <span>"Privacy & Security"</span>
                        </div>
                    </AccordionTrigger>
                    <AccordionContent class="text-muted-foreground px-2 pt-0 pb-4 leading-relaxed">
                        <div class="pl-11">
                            "Control who can see your profile and what data we collect. View our latest security audits and transparency reports."
                        </div>
                    </AccordionContent>
                </AccordionItem>
                <AccordionItem value="support" class="border-border bg-card rounded-lg border px-2 **:data-[slot=accordion-content]:p-0!">
                    <AccordionTrigger class="items-center px-1 py-3 font-semibold hover:no-underline">
                        <div class="flex items-center gap-3">
                            <div class="bg-muted rounded-lg flex size-8 items-center justify-center">
                                <Icon icon=lucide::HELP_CIRCLE_ICON class="text-muted-foreground size-4" />
                            </div>
                            <span>"Help & Support"</span>
                        </div>
                    </AccordionTrigger>
                    <AccordionContent class="text-muted-foreground px-2 pt-0 pb-4 leading-relaxed">
                        <div class="pl-11">
                            "Access our help center, community forums, and contact support. We're here to help you 24/7."
                        </div>
                    </AccordionContent>
                </AccordionItem>
            </Accordion>
        </div>
    }
}

#[component]
pub fn CAccordion7() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Frame stacked=true spacing=FrameSpacing::Sm>
                <FramePanel>
                    <Accordion multiple=false default_value=["account"] class="border-none">
                        <AccordionItem value="account" class="border-none bg-transparent **:data-[slot=accordion-content]:p-0!">
                            <AccordionTrigger class="items-center px-1 py-1 font-semibold hover:no-underline">
                                <div class="flex items-center gap-3">
                                    <div class="bg-muted rounded-lg flex size-8 items-center justify-center">
                                        <Icon icon=lucide::SETTINGS_ICON class="text-muted-foreground size-4" />
                                    </div>
                                    <span>"Account Settings"</span>
                                    <Badge variant=BadgeVariant::SuccessLight class="ms-1">"New"</Badge>
                                </div>
                            </AccordionTrigger>
                            <AccordionContent class="text-muted-foreground p-0 ps-1!">
                                <div class="ps-11! pe-2">
                                    "Manage your account preferences, security settings, and personal information. You can also configure two-factor authentication here."
                                </div>
                            </AccordionContent>
                        </AccordionItem>
                    </Accordion>
                </FramePanel>
                <FramePanel>
                    <Accordion multiple=false default_value=["account"] class="border-none">
                        <AccordionItem value="privacy" class="border-none bg-transparent **:data-[slot=accordion-content]:p-0!">
                            <AccordionTrigger class="items-center px-1 py-1 font-semibold hover:no-underline">
                                <div class="flex items-center gap-3">
                                    <div class="bg-muted rounded-lg flex size-8 items-center justify-center">
                                        <Icon icon=lucide::LOCK_ICON class="text-muted-foreground size-4" />
                                    </div>
                                    <span>"Privacy & Security"</span>
                                </div>
                            </AccordionTrigger>
                            <AccordionContent class="text-muted-foreground p-0 ps-1!">
                                <div class="ps-11! pe-2">
                                    "Control who can see your profile and what data we collect. View our latest security audits and transparency reports."
                                </div>
                            </AccordionContent>
                        </AccordionItem>
                    </Accordion>
                </FramePanel>
                <FramePanel>
                    <Accordion multiple=false default_value=["account"] class="border-none">
                        <AccordionItem value="support" class="border-none bg-transparent **:data-[slot=accordion-content]:p-0!">
                            <AccordionTrigger class="items-center px-1 py-1 font-semibold hover:no-underline">
                                <div class="flex items-center gap-3">
                                    <div class="bg-muted rounded-lg flex size-8 items-center justify-center">
                                        <Icon icon=lucide::HELP_CIRCLE_ICON class="text-muted-foreground size-4" />
                                    </div>
                                    <span>"Help & Support"</span>
                                </div>
                            </AccordionTrigger>
                            <AccordionContent class="text-muted-foreground p-0 ps-1!">
                                <div class="ps-11! pe-2">
                                    "Access our help center, community forums, and contact support. We're here to help you 24/7."
                                </div>
                            </AccordionContent>
                        </AccordionItem>
                    </Accordion>
                </FramePanel>
            </Frame>
        </div>
    }
}

#[component]
pub fn CAccordion8() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Accordion multiple=false default_value=["details"] class="space-y-2 border-none">
                <AccordionItem value="product-info" class="border-border rounded-lg border bg-transparent px-4">
                    <AccordionTrigger class="items-center py-3 font-medium hover:no-underline">
                        "Product Overview"
                    </AccordionTrigger>
                    <AccordionContent class="text-muted-foreground h-auto">
                        "This product is designed for high-performance enterprise environments requiring maximum reliability."
                    </AccordionContent>
                </AccordionItem>
                <AccordionItem value="details" class="border-border rounded-lg border bg-transparent px-4">
                    <AccordionTrigger class="items-center py-3 font-medium hover:no-underline">
                        "Additional Details"
                    </AccordionTrigger>
                    <AccordionContent class="text-muted-foreground h-auto">
                        <Accordion multiple=false default_value=["sub-item-1"] class="space-y-2 border-none">
                            <AccordionItem value="sub-item-1" class="border-border rounded-lg border bg-transparent px-3">
                                <AccordionTrigger class="text-foreground items-center py-3 font-medium hover:no-underline">
                                    "Technical Specifications"
                                </AccordionTrigger>
                                <AccordionContent class="text-sm">
                                    "Detailed technical specs including dimensions, weight, and power requirements."
                                </AccordionContent>
                            </AccordionItem>
                            <AccordionItem value="sub-item-2" class="border-border rounded-lg border bg-transparent px-3">
                                <AccordionTrigger class="text-foreground items-center py-3 font-medium hover:no-underline">
                                    "Compatibility"
                                </AccordionTrigger>
                                <AccordionContent class="text-sm">
                                    "List of supported devices and operating systems for this product."
                                </AccordionContent>
                            </AccordionItem>
                        </Accordion>
                    </AccordionContent>
                </AccordionItem>
                <AccordionItem value="shipping" class="border-border rounded-lg border bg-transparent px-4">
                    <AccordionTrigger class="items-center py-3 font-medium hover:no-underline">
                        "Shipping & Returns"
                    </AccordionTrigger>
                    <AccordionContent class="text-muted-foreground h-auto">
                        "Free standard shipping on orders over $500. 30-day return policy applies."
                    </AccordionContent>
                </AccordionItem>
            </Accordion>
        </div>
    }
}

#[component]
pub fn CAccordion9() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Frame stacked=true spacing=FrameSpacing::Sm>
                <FramePanel>
                    <Accordion multiple=false default_value=["1"] class="border-none">
                        <AccordionItem value="1" class="border-none bg-transparent p-0 **:data-[slot=accordion-content]:p-0!">
                            <AccordionTrigger class="items-center px-1 py-1 hover:no-underline">
                                <div class="flex items-center gap-2">
                                    <Avatar class="size-8 border">
                                        <AvatarImage src="https://images.unsplash.com/photo-1535713875002-d1d0cf377fde?w=96&h=96&dpr=2&q=80" alt="Alex Johnson" />
                                        <AvatarFallback class="text-xs">"AJ"</AvatarFallback>
                                    </Avatar>
                                    <div class="inline-flex items-center gap-2">
                                        <span class="text-foreground/90 font-semibold tracking-tight">
                                            "Alex Johnson"
                                        </span>
                                        <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm>
                                            "Admin"
                                        </Badge>
                                    </div>
                                </div>
                            </AccordionTrigger>
                            <AccordionContent class="text-muted-foreground py-0 pl-11">
                                "Alex has full administrative access to the platform, including billing management, user provisioning, and security configurations."
                            </AccordionContent>
                        </AccordionItem>
                    </Accordion>
                </FramePanel>
                <FramePanel>
                    <Accordion multiple=false default_value=["1"] class="border-none">
                        <AccordionItem value="2" class="border-none bg-transparent p-0 **:data-[slot=accordion-content]:p-0!">
                            <AccordionTrigger class="items-center px-1 py-1 hover:no-underline">
                                <div class="flex items-center gap-2">
                                    <Avatar class="size-8 border">
                                        <AvatarImage src="https://images.unsplash.com/photo-1519699047748-de8e457a634e?w=96&h=96&dpr=2&q=80" alt="Sarah Chen" />
                                        <AvatarFallback class="text-xs">"SC"</AvatarFallback>
                                    </Avatar>
                                    <div class="inline-flex items-center gap-2">
                                        <span class="text-foreground/90 font-semibold tracking-tight">
                                            "Sarah Chen"
                                        </span>
                                        <Badge variant=BadgeVariant::Secondary size=BadgeSize::Sm>
                                            "Viewer"
                                        </Badge>
                                    </div>
                                </div>
                            </AccordionTrigger>
                            <AccordionContent class="text-muted-foreground py-0 pl-11">
                                "Sarah has read-only access to projects and reports. She cannot modify settings or invite new members."
                            </AccordionContent>
                        </AccordionItem>
                    </Accordion>
                </FramePanel>
                <FramePanel>
                    <Accordion multiple=false default_value=["1"] class="border-none">
                        <AccordionItem value="3" class="border-none bg-transparent p-0 **:data-[slot=accordion-content]:p-0!">
                            <AccordionTrigger class="items-center px-1 py-1 hover:no-underline">
                                <div class="flex items-center gap-2">
                                    <Avatar class="size-8 border">
                                        <AvatarImage src="https://images.unsplash.com/photo-1584308972272-9e4e7685e80f?w=96&h=96&dpr=2&q=80" alt="Michael Rodriguez" />
                                        <AvatarFallback class="text-xs">"MR"</AvatarFallback>
                                    </Avatar>
                                    <div class="inline-flex items-center gap-2">
                                        <span class="text-foreground/90 font-semibold tracking-tight">
                                            "Michael Rodriguez"
                                        </span>
                                        <Badge variant=BadgeVariant::Secondary size=BadgeSize::Sm>
                                            "Editor"
                                        </Badge>
                                    </div>
                                </div>
                            </AccordionTrigger>
                            <AccordionContent class="text-muted-foreground py-0 pl-11">
                                "Michael is part of the design team and has permissions to edit projects, manage assets, and update design system components."
                            </AccordionContent>
                        </AccordionItem>
                    </Accordion>
                </FramePanel>
            </Frame>
        </div>
    }
}

#[component]
pub fn CAccordion10() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Accordion multiple=false default_value=["item-1"]>
                <AccordionItem value="item-1">
                    <AccordionTrigger class="flex-row-reverse items-center justify-end gap-3 py-3 hover:no-underline *:data-[slot=accordion-trigger-icon]:hidden">
                        <span class="text-foreground/90 font-medium">"Can I use this for my project?"</span>
                        <Icon icon=lucide::CHEVRON_RIGHT_ICON class="text-muted-foreground size-4 shrink-0 transition-transform duration-200 group-aria-expanded/accordion-trigger:rotate-90" />
                    </AccordionTrigger>
                    <AccordionContent class="text-muted-foreground ps-7 leading-relaxed">
                        "Yes, you can use ReUI for any of your personal or commercial projects. The library is distributed under the MIT license."
                    </AccordionContent>
                </AccordionItem>
                <AccordionItem value="item-2">
                    <AccordionTrigger class="flex-row-reverse items-center justify-end gap-3 py-3 hover:no-underline *:data-[slot=accordion-trigger-icon]:hidden">
                        <span class="text-foreground/90 font-medium">"Is there a Figma file available?"</span>
                        <Icon icon=lucide::CHEVRON_RIGHT_ICON class="text-muted-foreground size-4 shrink-0 transition-transform duration-200 group-aria-expanded/accordion-trigger:rotate-90" />
                    </AccordionTrigger>
                    <AccordionContent class="text-muted-foreground ps-7 leading-relaxed">
                        "We are currently working on a comprehensive Figma design system that will be released soon to all ReUI users."
                    </AccordionContent>
                </AccordionItem>
                <AccordionItem value="item-3">
                    <AccordionTrigger class="flex-row-reverse items-center justify-end gap-3 py-3 hover:no-underline *:data-[slot=accordion-trigger-icon]:hidden">
                        <span class="text-foreground/90 font-medium">"How do I contribute to ReUI?"</span>
                        <Icon icon=lucide::CHEVRON_RIGHT_ICON class="text-muted-foreground size-4 shrink-0 transition-transform duration-200 group-aria-expanded/accordion-trigger:rotate-90" />
                    </AccordionTrigger>
                    <AccordionContent class="text-muted-foreground ps-7 leading-relaxed">
                        "You can contribute by reporting bugs, suggesting features, or submitting pull requests on our GitHub repository."
                    </AccordionContent>
                </AccordionItem>
            </Accordion>
        </div>
    }
}

#[component]
pub fn CAccordion11() -> impl IntoView {
    view! {
        <div class="mx-auto mb-auto w-full max-w-lg">
            <Accordion multiple=false default_value=["pos-app"] class="border-border rounded-lg overflow-hidden border">
                <AccordionItem value="add-products" class="bg-transparent px-4">
                    <AccordionTrigger class="items-center py-4 font-semibold hover:no-underline">
                        <div class="flex w-full items-center justify-between pr-4">
                            <div class="flex items-center justify-center gap-3">
                                <div class="flex size-5 items-center justify-center">
                                    <Icon icon=lucide::CIRCLE_CHECK_ICON class="fill-success text-background size-5" />
                                </div>
                                <span class="text-sm font-medium">"Add products"</span>
                            </div>
                            <Badge variant=BadgeVariant::SuccessLight>"Ready"</Badge>
                        </div>
                    </AccordionTrigger>
                    <AccordionContent class="text-muted-foreground pr-0 pb-4 pl-8 leading-relaxed">
                        "Your products have been successfully added and are ready for sale."
                    </AccordionContent>
                </AccordionItem>
                <AccordionItem value="pos-app" class="bg-transparent px-4">
                    <AccordionTrigger class="items-center py-4 font-semibold hover:no-underline">
                        <div class="flex w-full items-center justify-between pr-4">
                            <div class="flex items-center gap-3">
                                <div class="flex size-5 items-center justify-center rounded-full bg-yellow-100 dark:bg-yellow-950">
                                    <div class="size-2 rounded-full bg-yellow-500" />
                                </div>
                                <span class="text-foreground text-sm font-medium">
                                    "Get the point of sale application"
                                </span>
                            </div>
                        </div>
                    </AccordionTrigger>
                    <AccordionContent class="pt-2 pl-8">
                        <div class="flex flex-col gap-6 md:flex-row md:items-start md:justify-between">
                            <div class="flex-1 space-y-6">
                                <p class="text-muted-foreground text-sm leading-relaxed">
                                    "Scan the QR code or send yourself the link to get the app. The mobile app is where you'll manage orders, track inventory, and view analytics on the go."
                                </p>
                                <ButtonGroup>
                                    <Input attr:placeholder="james@alignui.com" />
                                    <Button variant=ButtonVariant::Outline attr:aria-label="Send link">
                                        "Send link"
                                    </Button>
                                </ButtonGroup>
                            </div>
                            <div class="bg-muted/30 border-border rounded-lg flex shrink-0 items-center justify-center border p-3">
                                <Icon icon=lucide::QR_CODE_ICON class="size-20" stroke_width="1.5" />
                            </div>
                        </div>
                    </AccordionContent>
                </AccordionItem>
                <AccordionItem value="price-stock" class="bg-transparent px-4">
                    <AccordionTrigger class="items-center py-4 font-semibold hover:no-underline">
                        <div class="flex w-full items-center justify-between pr-4">
                            <div class="flex items-center gap-3">
                                <div class="flex size-5 items-center justify-center">
                                    <Spinner class="opacity-60" />
                                </div>
                                <span class="text-muted-foreground text-sm font-medium">
                                    "Product price & stock"
                                </span>
                            </div>
                        </div>
                    </AccordionTrigger>
                    <AccordionContent class="text-muted-foreground pl-8 text-sm leading-relaxed">
                        "Configure your product pricing and manage stock levels across all locations."
                    </AccordionContent>
                </AccordionItem>
            </Accordion>
        </div>
    }
}
