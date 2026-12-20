use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCheckbox10() -> impl IntoView {
    view! {
        <Frame class="w-full max-w-xs" spacing=FrameSpacing::Sm>
            <FrameHeader>
                <FrameTitle>"Notification Settings"</FrameTitle>
            </FrameHeader>
            <FramePanel class="overflow-hidden p-0!">
                <FieldGroup class="gap-0">
                    <Field>
                        <FieldLabel class="p-3">
                            <Checkbox default_checked=true />
                            <FieldTitle>"Push notifications"</FieldTitle>
                        </FieldLabel>
                    </Field>
                    <Separator />
                    <Field>
                        <FieldLabel class="p-3">
                            <Checkbox />
                            <FieldTitle>"Email notifications"</FieldTitle>
                        </FieldLabel>
                    </Field>
                    <Separator />
                    <Field>
                        <FieldLabel class="p-3">
                            <Checkbox />
                            <FieldTitle>"SMS notifications"</FieldTitle>
                        </FieldLabel>
                    </Field>
                </FieldGroup>
            </FramePanel>
        </Frame>
    }
}
