use leptos::prelude::*;
use rustui::*;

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
