use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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
