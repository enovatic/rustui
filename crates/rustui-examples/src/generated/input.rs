// @generated par tools/codegen/port.mjs depuis registry-reui/bases/base/components/input (MIT, Keenthemes Inc). Ne pas modifier.
use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CInput1() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <Input attr:id="basic-input" r#type="text" attr:placeholder="Basic Input" />
        </Field>
    }
}

#[component]
pub fn CInput2() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel html_for="input-demo-email">"Email"</FieldLabel>
            <Input attr:id="input-demo-email" r#type="email" attr:placeholder="name@example.com" />
        </Field>
    }
}

#[component]
pub fn CInput3() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="input-demo-username">"Username"</FieldLabel>
            <Input attr:id="input-demo-username" r#type="text" attr:placeholder="Enter your username" />
            <FieldDescription>"Choose a unique username for your account."</FieldDescription>
        </Field>
    }
}

#[component]
pub fn CInput4() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="input-demo-disabled">"Email"</FieldLabel>
            <Input attr:id="input-demo-disabled" r#type="email" attr:placeholder="Email" disabled=true />
        </Field>
    }
}

#[component]
pub fn CInput5() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="input-demo-error">"Email"</FieldLabel>
            <Input attr:id="input-demo-error" r#type="email" attr:placeholder="name@example.com" attr:aria-invalid="true" />
            <FieldError>"Please enter a valid email address."</FieldError>
        </Field>
    }
}

#[component]
pub fn CInput6() -> impl IntoView {
    let value = RwSignal::new("".to_string());
    view! {
        <Field class="max-w-xs">
            <div class="flex items-center justify-between">
                <FieldLabel html_for="bio">"Description"</FieldLabel>
                <span class="text-muted-foreground text-xs">
                    {move || (value.get().encode_utf16().count() as i32).to_string()}
                    "/"
                    {"50"}
                </span>
            </div>
            <Input attr:id="bio" attr:maxlength="50" prop:value=move || value.get() attr:value=move || value.get() on:input=move |ev| value.set(event_target_value(&ev)) attr:placeholder="Description of your project" />
        </Field>
    }
}

#[component]
pub fn CInput7() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="input-demo-password">"Password"</FieldLabel>
            <Input attr:id="input-demo-password" r#type="password" attr:placeholder="Password" />
        </Field>
    }
}

#[component]
pub fn CInput8() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="input-demo-tel">"Phone"</FieldLabel>
            <Input attr:id="input-demo-tel" r#type="tel" attr:placeholder="+1 (555) 123-4567" />
        </Field>
    }
}

#[component]
pub fn CInput9() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="input-demo-url">"URL"</FieldLabel>
            <Input attr:id="input-demo-url" r#type="url" attr:placeholder="https://example.com" />
        </Field>
    }
}

#[component]
pub fn CInput10() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="input-demo-number">"Number"</FieldLabel>
            <Input attr:id="input-demo-number" r#type="number" attr:placeholder="123" />
        </Field>
    }
}

#[component]
pub fn CInput11() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="input-demo-date">"Date"</FieldLabel>
            <Input attr:id="input-demo-date" r#type="date" />
        </Field>
    }
}

#[component]
pub fn CInput12() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="input-demo-file">"File"</FieldLabel>
            <Input attr:id="input-demo-file" r#type="file" />
        </Field>
    }
}

#[component]
pub fn CInput13() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="company">
                "Company "
                <span class="text-destructive">"*"</span>
            </FieldLabel>
            <Input attr:id="company" attr:placeholder="Wotso Inc." />
        </Field>
    }
}

#[component]
pub fn CInput14() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="input-demo-time">"Time"</FieldLabel>
            <Input attr:id="input-demo-time" r#type="time" />
        </Field>
    }
}

#[component]
pub fn CInput15() -> impl IntoView {
    view! {
        <form class="w-full">
            <FieldGroup>
                <div class="grid grid-cols-2 gap-4">
                    <Field>
                        <FieldLabel html_for="form-phone">"Phone"</FieldLabel>
                        <Input attr:id="form-phone" r#type="tel" attr:placeholder="+1 (555) 123-4567" />
                    </Field>
                    <Field>
                        <FieldLabel html_for="form-country">"Country"</FieldLabel>
                        <Select default_value="us">
                            <SelectTrigger id="form-country">
                                <SelectValue />
                            </SelectTrigger>
                            <SelectContent>
                                <SelectItem value="us">"United States"</SelectItem>
                                <SelectItem value="uk">"United Kingdom"</SelectItem>
                                <SelectItem value="ca">"Canada"</SelectItem>
                            </SelectContent>
                        </Select>
                    </Field>
                </div>
                <Field>
                    <FieldLabel html_for="form-address">"Address"</FieldLabel>
                    <Input attr:id="form-address" r#type="text" attr:placeholder="123 Main St" />
                </Field>
                <div class="flex justify-end gap-3 pt-4">
                    <Button r#type="button" variant=ButtonVariant::Outline>"Cancel"</Button>
                    <Button r#type="submit">"Submit"</Button>
                </div>
            </FieldGroup>
        </form>
    }
}

#[component]
pub fn CInput16() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <div class="flex items-center gap-2">
                <FieldLabel html_for="username">"Username"</FieldLabel>
                <Tooltip>
                    <TooltipTrigger class="inline-flex items-center">
                        <Icon icon=lucide::HELP_CIRCLE_ICON class="text-muted-foreground size-3.5" />
                    </TooltipTrigger>
                    <TooltipContent>"Your unique identifier on the platform."</TooltipContent>
                </Tooltip>
            </div>
            <Input attr:id="username" attr:placeholder="johndoe" />
            <FieldDescription>"Your unique identifier on the platform."</FieldDescription>
        </Field>
    }
}

#[component]
pub fn CInput17() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <div class="flex items-center gap-2">
                <FieldLabel html_for="api-key">"API Key"</FieldLabel>
                <Badge variant=BadgeVariant::SuccessLight>"New"</Badge>
            </div>
            <Input attr:id="api-key" attr:placeholder="9f82a1c4b7e243d8a6c9f1e2a3b4c5d6" />
        </Field>
    }
}

#[component]
pub fn CInput18() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <div class="flex items-center justify-between gap-2">
                <FieldLabel html_for="middle-name">"Middle Name"</FieldLabel>
                <Badge variant=BadgeVariant::WarningOutline size=BadgeSize::Sm>"Optional"</Badge>
            </div>
            <Input attr:id="middle-name" attr:placeholder="Alexander" />
        </Field>
    }
}

#[component]
pub fn CInput19() -> impl IntoView {
    let is_visible = RwSignal::new(false);
    view! {
        <Field class="w-full max-w-xs">
            <div class="flex items-center justify-between">
                <FieldLabel html_for="password-link">"Password"</FieldLabel>
                <a href="#" class="text-primary text-xs font-medium hover:underline">"Forgot password?"</a>
            </div>
            <div class="relative">
                <Input attr:id="password-link" r#type=Signal::derive(move || if is_visible.get() { "text".to_string() } else { "password".to_string() }) class="pe-9" />
                <button aria-label=move || if is_visible.get() { "Hide password" } else { "Show password" } aria-pressed=move || is_visible.get().to_string() class="text-muted-foreground/80 hover:text-foreground focus-visible:border-ring focus-visible:ring-ring/50 absolute inset-y-0 end-0 flex h-full w-9 items-center justify-center rounded-e-md transition-[color,box-shadow] outline-none focus:z-10 focus-visible:ring-[3px] disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50" on:click=move |_| is_visible.set(!is_visible.get()) type="button">
                    {move || if is_visible.get() { view! {
                                <Icon icon=lucide::EYE_OFF_ICON decorative=false attr:aria-hidden="true" />
                        }.into_any() } else { view! {
                                <Icon icon=lucide::EYE_ICON decorative=false attr:aria-hidden="true" />
                    }.into_any() }}
                </button>
            </div>
        </Field>
    }
}

#[component]
pub fn CInput20() -> impl IntoView {
    view! {
        <Field orientation=FieldOrientation::Horizontal class="w-full max-w-xs">
            <FieldLabel html_for="horizontal-name" class="w-24">"Name"</FieldLabel>
            <Input attr:id="horizontal-name" attr:placeholder="John Doe" />
        </Field>
    }
}

#[component]
pub fn CInput21() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="security-code">"Security Code"</FieldLabel>
            <Input attr:id="security-code" attr:placeholder="Enter your security code" attr:aria-invalid="true" />
            <FieldError class="mt-2 space-y-1.5 text-xs">
                <div class="flex items-center gap-1.5">
                    <Icon icon=lucide::CIRCLE_ALERT_ICON class="size-3.5" />
                    <span>"Code must be at least 12 characters long"</span>
                </div>
                <div class="flex items-center gap-1.5">
                    <Icon icon=lucide::CIRCLE_ALERT_ICON class="size-3.5" />
                    <span>"Code must contain at least one uppercase letter"</span>
                </div>
                <div class="flex items-center gap-1.5">
                    <Icon icon=lucide::CIRCLE_ALERT_ICON class="size-3.5" />
                    <span>"Code cannot include common words or patterns"</span>
                </div>
            </FieldError>
        </Field>
    }
}

#[component]
pub fn CInput24() -> impl IntoView {
    let is_focused = RwSignal::new(false);
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="pulsed-input">"Pulsed Background"</FieldLabel>
            <div class="relative">
                <div class=move || if is_focused.get() { "bg-primary/20 pointer-events-none absolute inset-0 rounded-md transition-opacity duration-300 opacity-0" } else { "bg-primary/20 pointer-events-none absolute inset-0 rounded-md transition-opacity duration-300 animate-pulse" } />
                <Input attr:id="pulsed-input" attr:placeholder="Animation stops on focus..." on:focus=move |_| is_focused.set(true) on:blur=move |_| is_focused.set(false) class="focus-visible:bg-background relative bg-transparent shadow-none transition-colors duration-300" />
            </div>
        </Field>
    }
}

#[component]
pub fn CInput25() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel html_for="custom-focus">"Custom Focus"</FieldLabel>
            <Input attr:id="custom-focus" class="focus-visible:border-emerald-500 focus-visible:ring-emerald-500/50" attr:placeholder="Green focus ring" />
        </Field>
    }
}

#[component]
pub fn CInput26() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel html_for="subtle-bg">"Subtle Background"</FieldLabel>
            <Input attr:id="subtle-bg" class="bg-muted focus-visible:bg-muted hover:bg-muted transition-colors duration-300" attr:placeholder="Enter text..." />
        </Field>
    }
}

#[component]
pub fn CInput27() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel html_for="bottom-border">"Bottom Border Only"</FieldLabel>
            <Input attr:id="bottom-border" class="focus-visible:border-primary rounded-none border-x-0 border-t-0 border-b-2 px-0 shadow-none focus-visible:ring-0" attr:placeholder="Type here..." />
        </Field>
    }
}

#[component]
pub fn CInput28() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel html_for="color-picker">"Theme Color"</FieldLabel>
            <Input attr:id="color-picker" r#type="color" class="h-10 w-20 cursor-pointer p-1" attr:value="#3b82f6" />
        </Field>
    }
}

#[component]
pub fn CInput30() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel html_for="pill-input">"Search"</FieldLabel>
            <Input attr:id="pill-input" class="rounded-full px-4" attr:placeholder="Search everything..." />
        </Field>
    }
}

#[component]
pub fn CInput31() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel html_for="minimal-input">"Invisible Input"</FieldLabel>
            <Input attr:id="minimal-input" attr:placeholder="Type here..." class="border-none bg-transparent p-0 shadow-none focus-visible:ring-0" />
        </Field>
    }
}
