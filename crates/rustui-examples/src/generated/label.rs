// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/label (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CLabel1() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <Label html_for="label-demo-username">"Username"</Label>
            <Input attr:id="label-demo-username" attr:placeholder="Enter your username…" />
        </Field>
    }
}

#[component]
pub fn CLabel2() -> impl IntoView {
    view! {
        <Field orientation=FieldOrientation::Horizontal class="mx-auto w-auto">
            <Checkbox id="label-demo-terms" />
            <Label html_for="label-demo-terms">"Accept terms and conditions"</Label>
        </Field>
    }
}

#[component]
pub fn CLabel3() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <Label html_for="label-demo-message">"Message"</Label>
            <Textarea attr:id="label-demo-message" attr:placeholder="Type your message here…" />
        </Field>
    }
}

#[component]
pub fn CLabel4() -> impl IntoView {
    view! {
        <Field attr:data-disabled="true" class="w-full max-w-xs">
            <Label html_for="label-demo-disabled">"Disabled Field"</Label>
            <Input attr:id="label-demo-disabled" attr:placeholder="Disabled input…" disabled=true />
        </Field>
    }
}

#[component]
pub fn CLabel5() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <Label html_for="label-required">
                "Email address"
                <span class="text-destructive">"*"</span>
            </Label>
            <Input attr:id="label-required" r#type="email" attr:placeholder="you@example.com" attr:required="" />
        </Field>
    }
}

#[component]
pub fn CLabel6() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <Label html_for="label-optional">
                "Phone number"
                <span class="text-muted-foreground">"(optional)"</span>
            </Label>
            <Input attr:id="label-optional" r#type="tel" attr:placeholder="+1 (555) 000-0000" />
        </Field>
    }
}

#[component]
pub fn CLabel7() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <Label html_for="label-tooltip" class="gap-1">
                "API Key"
                <TooltipProvider>
                    <Tooltip>
                        <TooltipTrigger class="inline-flex items-center">
                            <span class="text-muted-foreground inline-flex cursor-help">
                                <Icon icon=lucide::INFO_ICON class="size-3.5" />
                            </span>
                        </TooltipTrigger>
                        <TooltipContent>
                            <p>"Your API key can be found in the developer settings."</p>
                        </TooltipContent>
                    </Tooltip>
                </TooltipProvider>
            </Label>
            <Input attr:id="label-tooltip" attr:placeholder="sk_live_..." class="font-mono" />
        </Field>
    }
}

#[component]
pub fn CLabel8() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <Label html_for="label-badge" class="gap-2">
                "Webhook URL"
                <Badge variant=BadgeVariant::SuccessLight size=BadgeSize::Sm>"Active"</Badge>
            </Label>
            <Input attr:id="label-badge" r#type="url" attr:value="https://api.example.com/webhooks" class="font-mono text-xs" />
        </Field>
    }
}

#[component]
pub fn CLabel9() -> impl IntoView {
    let length = RwSignal::new(0);
    view! {
        <Field class="w-full max-w-xs">
            <Label html_for="label-counter" class="justify-between">
                "Bio"
                <span class="text-muted-foreground">
                    {move || length.get().to_string()}
                    "/200"
                </span>
            </Label>
            <Textarea attr:id="label-counter" attr:placeholder="Tell us about yourself…" attr:maxlength="200" on:input=move |ev| length.set(event_target_value(&ev).encode_utf16().count() as i32) />
        </Field>
    }
}

#[component]
pub fn CLabel10() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <div class="flex flex-col gap-1">
                <Label html_for="label-helper">"API Key"</Label>
                <FieldDescription>"Your secret key for API authentication"</FieldDescription>
            </div>
            <Input attr:id="label-helper" attr:placeholder="sk_live_..." class="font-mono" />
        </Field>
    }
}

#[component]
pub fn CLabel11() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs" attr:data-invalid="true">
            <Label html_for="label-error">"Email"</Label>
            <Input attr:id="label-error" r#type="email" attr:value="invalid-email" attr:aria-invalid="true" />
            <FieldError>"Please enter a valid email address"</FieldError>
        </Field>
    }
}

#[component]
pub fn CLabel12() -> impl IntoView {
    let is_editing = RwSignal::new(false);
    let value = RwSignal::new("My Awesome Project".to_string());
    view! {
        <Field class="w-full max-w-xs">
            <Label html_for="label-inline-edit" class="gap-2">
                "Project Name"
                <Button size=ButtonSize::IconXs variant=ButtonVariant::Ghost on:click=move |_| is_editing.set(!is_editing.get())>
                    {move || if is_editing.get() { view! {
                                <Icon icon=lucide::CHECK_ICON class="size-3.5" />
                        }.into_any() } else { view! {
                                <Icon icon=lucide::PENCIL_ICON class="size-3.5" />
                    }.into_any() }}
                </Button>
            </Label>
            {move || if is_editing.get() { view! {
                        <Input attr:id="label-inline-edit" prop:value=move || value.get() attr:value=move || value.get() on:input=move |ev| value.set(event_target_value(&ev)) attr:autofocus="" />
                }.into_any() } else { view! {
                        <FieldDescription>{move || value.get()}</FieldDescription>
            }.into_any() }}
        </Field>
    }
}

#[component]
pub fn CLabel13() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <Label html_for="label-status" class="gap-1.5">
                "Server Status"
                <span class="relative flex size-2">
                    <span class="absolute inline-flex size-full animate-ping rounded-full bg-green-400 opacity-75" />
                    <span class="relative inline-flex size-2 rounded-full bg-green-500" />
                </span>
            </Label>
            <Input attr:id="label-status" attr:value="Online" disabled=true />
        </Field>
    }
}
