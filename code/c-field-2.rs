use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CField2() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <FieldGroup>
                <Field>
                    <FieldLabel html_for="ticket-subject">"Subject"</FieldLabel>
                    <Input attr:id="ticket-subject" attr:placeholder="Briefly describe the issue" />
                    <FieldDescription>"Use a clear and descriptive subject line."</FieldDescription>
                </Field>
                <Field>
                    <div class="flex items-center justify-between">
                        <FieldLabel html_for="ticket-message">"Message"</FieldLabel>
                        <span class="text-muted-foreground text-xs">"0/500"</span>
                    </div>
                    <Textarea attr:id="ticket-message" attr:placeholder="Tell us more about your problem…" class="min-h-[120px]" />
                    <FieldDescription>
                        "Include any relevant details to help us resolve your issue."
                    </FieldDescription>
                </Field>
            </FieldGroup>
        </div>
    }
}
