// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/collapsible (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CCollapsible1() -> impl IntoView {
    view! {
        <div class="h-48 w-full max-w-xs">
            <Collapsible class="flex w-full flex-col gap-2">
                <div class="flex items-center justify-between gap-4 px-2">
                    <h4 class="text-sm font-semibold">"Order #4189"</h4>
                    <CollapsibleTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Icon).with_class("size-8")>
                        <Icon icon=lucide::CHEVRONS_UP_DOWN_ICON decorative=false attr:aria-hidden="true" class="size-4" />
                        <span class="sr-only">"Toggle details"</span>
                    </CollapsibleTrigger>
                </div>
                <div class="bg-muted/30 rounded-lg flex items-center justify-between border px-3 py-2 text-sm">
                    <span class="text-muted-foreground">"Status"</span>
                    <Badge variant=BadgeVariant::SuccessLight>"Shipped"</Badge>
                </div>
                <CollapsibleContent class="flex flex-col gap-2">
                    <div class="rounded-lg border px-3 py-2 text-sm">
                        <p class="font-medium">"Shipping address"</p>
                        <p class="text-muted-foreground">"100 Market St, San Francisco"</p>
                    </div>
                    <div class="rounded-lg border px-3 py-2 text-sm">
                        <p class="font-medium">"Items"</p>
                        <p class="text-muted-foreground">"2x Studio Headphones"</p>
                    </div>
                </CollapsibleContent>
            </Collapsible>
        </div>
    }
}

#[component]
pub fn CCollapsible2() -> impl IntoView {
    view! {
        <div class="h-40 w-full max-w-xs">
            <Collapsible class="flex flex-col gap-2" default_open=true>
                <CollapsibleTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("bg-background! w-full justify-start")>
                    <Icon icon=lucide::CHEVRON_RIGHT_ICON decorative=false attr:aria-hidden="true" class="size-4 group-aria-expanded/button:rotate-90" />
                    <span class="sr-only">"Toggle notification settings"</span>
                    "Notification settings"
                </CollapsibleTrigger>
                <CollapsibleContent>
                    <Card class="p-0">
                        <FieldGroup class="gap-0 divide-y">
                            <Field>
                                <FieldLabel class="px-3 py-2">
                                    <Checkbox default_checked=true />
                                    <FieldTitle>"Push notifications"</FieldTitle>
                                </FieldLabel>
                            </Field>
                            <Field>
                                <FieldLabel class="px-3 py-2">
                                    <Checkbox default_checked=false />
                                    <FieldTitle>"Email notifications"</FieldTitle>
                                </FieldLabel>
                            </Field>
                            <Field>
                                <FieldLabel class="px-3 py-2">
                                    <Checkbox default_checked=false />
                                    <FieldTitle>"SMS notifications"</FieldTitle>
                                </FieldLabel>
                            </Field>
                        </FieldGroup>
                    </Card>
                </CollapsibleContent>
            </Collapsible>
        </div>
    }
}

#[component]
pub fn CCollapsible3() -> impl IntoView {
    view! {
        <div class="h-40 w-full max-w-xs">
            <Card class="py-3">
                <CardContent class="px-3">
                    <Collapsible>
                        <CollapsibleTrigger class="flex w-full cursor-pointer items-center justify-between text-sm">
                            <span>"How do I reset my password?"</span>
                            <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false attr:aria-hidden="true" class="text-muted-foreground size-4 shrink-0 transition-transform in-aria-expanded:rotate-180" />
                        </CollapsibleTrigger>
                        <CollapsibleContent class="h-(--collapsible-panel-height) overflow-hidden transition-[height] duration-200 ease-out data-ending-style:h-0 data-starting-style:h-0 motion-reduce:transition-none">
                            <div class="text-muted-foreground pt-3 text-sm">
                                r#"You can reset your password by clicking the "Forgot Password" link on the login page. We'll send you an email with instructions to create a new password."#
                            </div>
                        </CollapsibleContent>
                    </Collapsible>
                </CardContent>
            </Card>
        </div>
    }
}

#[component]
pub fn CCollapsible4() -> impl IntoView {
    view! {
        <div class="h-72 w-full max-w-xs">
            <Collapsible class="relative">
                <Card>
                    <CardHeader class="flex items-center justify-between">
                        <CardTitle class="text-sm">"3 days remaining in cycle"</CardTitle>
                        <CardAction>
                            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Billing"</Button>
                        </CardAction>
                    </CardHeader>
                    <CardContent>
                        <div class="bg-muted/60 border-border rounded-lg space-y-2 border p-3">
                            <div class="flex justify-between text-sm font-medium">
                                <span>"$18.08 / $20"</span>
                                <span>"$200"</span>
                            </div>
                            <Progress value=90.0 class="**:data-[slot=progress-track]:bg-primary/20 **:data-[slot=progress-track]:h-1.5" />
                        </div>
                        <CollapsibleContent class="h-(--collapsible-panel-height) overflow-hidden transition-[height] duration-200 ease-out data-ending-style:h-0 data-starting-style:h-0 motion-reduce:transition-none">
                            <div class="flex flex-col gap-2.5 pt-6">
                                <div class="flex justify-between text-xs">
                                    <span class="text-muted-foreground font-medium">"Requests"</span>
                                    <span class="font-medium">"$210.84"</span>
                                </div>
                                <div class="flex justify-between text-xs">
                                    <span class="text-muted-foreground font-medium">"Active CPU"</span>
                                    <span class="font-medium">"$21.95"</span>
                                </div>
                                <div class="flex justify-between text-xs">
                                    <span class="text-muted-foreground font-medium">"Events"</span>
                                    <span class="font-medium">"$21.20"</span>
                                </div>
                                <div class="flex justify-between text-xs">
                                    <span class="text-muted-foreground font-medium">"Storage Usage"</span>
                                    <span class="font-medium">"$20.45"</span>
                                </div>
                            </div>
                        </CollapsibleContent>
                    </CardContent>
                </Card>
                <div class="absolute -bottom-3.5 left-1/2 -translate-x-1/2">
                    <CollapsibleTrigger render=button_as(ButtonVariant::Outline, ButtonSize::IconSm).with_class("bg-background! rounded-full shadow-sm")>
                        <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false attr:aria-hidden="true" class="size-3.5 transition-transform in-aria-expanded:rotate-180" />
                        <span class="sr-only">"Toggle details"</span>
                    </CollapsibleTrigger>
                </div>
            </Collapsible>
        </div>
    }
}

#[component]
pub fn CCollapsible5() -> impl IntoView {
    let is_open = RwSignal::new(false);
    view! {
        <div class="h-54 w-full max-w-xs">
            <Card size=CardSize::Sm>
                <CardHeader>
                    <CardTitle>"Unit Pricing"</CardTitle>
                </CardHeader>
                <CardContent>
                    <Collapsible open=is_open on_open_change=move |next| is_open.set(next) class="flex flex-col">
                        <div class="flex items-end gap-2">
                            <Field class="flex-1">
                                <FieldLabel class="sr-only">"Base Price"</FieldLabel>
                                <InputGroup>
                                    <InputGroupInput r#type="number" attr:placeholder="0.00" attr:value="19.00" />
                                    <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                                        <InputGroupText>"$"</InputGroupText>
                                    </InputGroupAddon>
                                </InputGroup>
                            </Field>
                            <CollapsibleTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Icon).with_class("shrink-0")>
                                <Icon icon=lucide::SETTINGS2_ICON decorative=false attr:aria-hidden="true" class="size-3.5" />
                            </CollapsibleTrigger>
                        </div>
                        <CollapsibleContent class="-mx-1 -mb-1 h-(--collapsible-panel-height) overflow-hidden px-1 pb-1 transition-[height] duration-200 ease-out data-ending-style:h-0 data-starting-style:h-0 motion-reduce:transition-none">
                            <FieldGroup class="gap-2 pt-3">
                                <Field>
                                    <FieldLabel>"Tax Rate (%)"</FieldLabel>
                                    <InputGroup>
                                        <InputGroupInput r#type="number" attr:placeholder="0" attr:value="15" />
                                        <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                                            <InputGroupText>"%"</InputGroupText>
                                        </InputGroupAddon>
                                    </InputGroup>
                                </Field>
                                <Field>
                                    <FieldLabel>"Discount (%)"</FieldLabel>
                                    <InputGroup>
                                        <InputGroupInput r#type="number" attr:placeholder="0" attr:value="0" />
                                        <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                                            <InputGroupText>"%"</InputGroupText>
                                        </InputGroupAddon>
                                    </InputGroup>
                                </Field>
                            </FieldGroup>
                        </CollapsibleContent>
                    </Collapsible>
                </CardContent>
            </Card>
        </div>
    }
}

#[component]
pub fn CCollapsible6() -> impl IntoView {
    view! {
        <div class="h-54 w-full max-w-xs">
            <Frame stacked=true dense=true spacing=FrameSpacing::Sm class="w-full">
                <Collapsible default_open=true>
                    <CollapsibleTrigger class="flex w-full">
                        <FrameHeader class="flex grow flex-row items-center justify-between gap-2">
                            <FrameTitle class="text-sm font-medium">"Deployment successful"</FrameTitle>
                            <Icon icon=lucide::CHEVRON_RIGHT_ICON decorative=false attr:aria-hidden="true" class="text-muted-foreground size-4 transition-transform in-aria-expanded:rotate-90" />
                        </FrameHeader>
                    </CollapsibleTrigger>
                    <CollapsibleContent>
                        <FramePanel>
                            <p class="text-muted-foreground text-xs leading-relaxed">
                                "Updated the core authentication logic and fixed a minor bug in the login flow. Improved session handling for better performance."
                            </p>
                        </FramePanel>
                    </CollapsibleContent>
                </Collapsible>
            </Frame>
        </div>
    }
}

#[component]
pub fn CCollapsible8() -> impl IntoView {
    view! {
        <div class="h-54 w-full max-w-xs">
            <Frame stacked=true dense=true spacing=FrameSpacing::Sm class="w-full">
                <Collapsible default_open=true>
                    <CollapsibleTrigger class="flex w-full">
                        <FrameHeader class="flex grow flex-row items-center justify-between gap-2">
                            <div class="flex items-center gap-2">
                                <Avatar class="relative size-5">
                                    <AvatarImage src="https://github.com/shadcn.png" alt="User" />
                                    <AvatarFallback>"JD"</AvatarFallback>
                                </Avatar>
                                <span class="text-foreground text-sm font-medium">"@shadcn"</span>
                            </div>
                            <Icon icon=lucide::CHEVRON_RIGHT_ICON decorative=false attr:aria-hidden="true" class="text-muted-foreground size-4 transition-transform in-aria-expanded:rotate-90" />
                        </FrameHeader>
                    </CollapsibleTrigger>
                    <CollapsibleContent>
                        <FramePanel>
                            <div class="space-y-2.5">
                                <div class="flex items-center gap-2">
                                    <Icon icon=lucide::MESSAGE_SQUARE_ICON decorative=false attr:aria-hidden="true" class="text-muted-foreground size-3.5" />
                                    <span class="text-muted-foreground text-xs">"Last activity:"</span>
                                    <span class="text-foreground text-xs font-medium">"2 hours ago"</span>
                                </div>
                                <div class="flex items-center gap-2">
                                    <Icon icon=lucide::CLOCK_ICON decorative=false attr:aria-hidden="true" class="text-muted-foreground size-3.5" />
                                    <span class="text-muted-foreground text-xs">"Online since:"</span>
                                    <span class="text-foreground text-xs font-medium">"Today, 9:00 AM"</span>
                                </div>
                                <div class="flex items-center gap-2">
                                    <Icon icon=lucide::MAP_PIN_ICON decorative=false attr:aria-hidden="true" class="text-muted-foreground size-3.5" />
                                    <span class="text-muted-foreground text-xs">"Location:"</span>
                                    <div class="flex items-center gap-1.5">
                                        <span class="text-foreground text-xs font-medium">"Canada"</span>
                                        <img src="https://flagcdn.com/ca.svg" alt="Canada" class="size-4 shrink-0 rounded-full border object-cover" />
                                    </div>
                                </div>
                            </div>
                        </FramePanel>
                    </CollapsibleContent>
                </Collapsible>
            </Frame>
        </div>
    }
}
