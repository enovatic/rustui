use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CField10() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <FieldGroup>
                <FieldSet>
                    <FieldLegend variant=FieldLegendVariant::Label>"Notification Channels"</FieldLegend>
                    <FieldGroup class="gap-4">
                        <Field orientation=FieldOrientation::Horizontal>
                            <FieldContent>
                                <FieldTitle>"Push Notifications"</FieldTitle>
                                <FieldDescription>
                                    "Alerts sent to your device in real time."
                                </FieldDescription>
                            </FieldContent>
                            <Switch id="notif-push" default_checked=true />
                        </Field>
                        <Field orientation=FieldOrientation::Horizontal>
                            <FieldContent>
                                <FieldTitle>"Email Digest"</FieldTitle>
                                <FieldDescription>
                                    "A daily summary of activity sent to your inbox."
                                </FieldDescription>
                            </FieldContent>
                            <Switch id="notif-email" default_checked=true />
                        </Field>
                        <Field orientation=FieldOrientation::Horizontal>
                            <FieldContent>
                                <FieldTitle>"SMS Alerts"</FieldTitle>
                                <FieldDescription>
                                    "Text messages for critical notifications only."
                                </FieldDescription>
                            </FieldContent>
                            <Switch id="notif-sms" />
                        </Field>
                    </FieldGroup>
                </FieldSet>
                <FieldSeparator />
                <FieldSet>
                    <FieldLegend variant=FieldLegendVariant::Label>"Notify me about"</FieldLegend>
                    <FieldGroup class="gap-4">
                        <Field orientation=FieldOrientation::Horizontal>
                            <Checkbox id="notif-comments" default_checked=true />
                            <FieldContent>
                                <FieldTitle>"Comments"</FieldTitle>
                                <FieldDescription>"When someone comments on your posts."</FieldDescription>
                            </FieldContent>
                        </Field>
                        <Field orientation=FieldOrientation::Horizontal>
                            <Checkbox id="notif-mentions" default_checked=true />
                            <FieldContent>
                                <FieldTitle>"Mentions"</FieldTitle>
                                <FieldDescription>
                                    "When someone mentions you in a conversation."
                                </FieldDescription>
                            </FieldContent>
                        </Field>
                        <Field orientation=FieldOrientation::Horizontal>
                            <Checkbox id="notif-updates" />
                            <FieldContent>
                                <FieldTitle>"Product Updates"</FieldTitle>
                                <FieldDescription>
                                    "News about new features and improvements."
                                </FieldDescription>
                            </FieldContent>
                        </Field>
                    </FieldGroup>
                </FieldSet>
            </FieldGroup>
        </div>
    }
}
