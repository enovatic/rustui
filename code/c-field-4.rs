use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CField4() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <FieldGroup>
                <FieldSet>
                    <FieldLegend variant=FieldLegendVariant::Label>"Email Notifications"</FieldLegend>
                    <FieldGroup class="gap-4">
                        <Field orientation=FieldOrientation::Horizontal>
                            <Checkbox id="notify-updates" default_checked=true />
                            <FieldContent>
                                <FieldTitle>"Product updates"</FieldTitle>
                                <FieldDescription>
                                    "Receive emails about new features and improvements."
                                </FieldDescription>
                            </FieldContent>
                        </Field>
                        <Field orientation=FieldOrientation::Horizontal>
                            <Checkbox id="notify-security" default_checked=true disabled=true />
                            <FieldContent>
                                <FieldTitle>"Security alerts"</FieldTitle>
                                <FieldDescription>
                                    "Critical security notifications cannot be disabled."
                                </FieldDescription>
                            </FieldContent>
                        </Field>
                    </FieldGroup>
                </FieldSet>
                <FieldSet>
                    <FieldLegend variant=FieldLegendVariant::Label>"Profile Privacy"</FieldLegend>
                    <RadioGroup default_value="public">
                        <FieldGroup class="gap-2">
                            <Field orientation=FieldOrientation::Horizontal>
                                <RadioGroupItem value="public" id="privacy-public" />
                                <FieldLabel html_for="privacy-public" class="font-normal">
                                    "Public - visible to everyone"
                                </FieldLabel>
                            </Field>
                            <Field orientation=FieldOrientation::Horizontal>
                                <RadioGroupItem value="private" id="privacy-private" />
                                <FieldLabel html_for="privacy-private" class="font-normal">
                                    "Private - only visible to you"
                                </FieldLabel>
                            </Field>
                        </FieldGroup>
                    </RadioGroup>
                </FieldSet>
            </FieldGroup>
        </div>
    }
}
