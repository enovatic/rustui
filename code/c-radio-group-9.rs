use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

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
