use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSwitch8() -> impl IntoView {
    view! {
        <Frame class="w-full max-w-xs" spacing=FrameSpacing::Sm>
            <FrameHeader>
                <FrameTitle>"Privacy Settings"</FrameTitle>
            </FrameHeader>
            <FramePanel class="overflow-hidden p-0!">
                <FieldGroup class="gap-0">
                    <Field>
                        <FieldLabel class="justify-between p-3">
                            <FieldTitle>"Profile visibility"</FieldTitle>
                            <Switch default_checked=true />
                        </FieldLabel>
                    </Field>
                    <Separator />
                    <Field>
                        <FieldLabel class="justify-between p-3">
                            <FieldTitle>"Show online status"</FieldTitle>
                            <Switch default_checked=true />
                        </FieldLabel>
                    </Field>
                    <Separator />
                    <Field>
                        <FieldLabel class="justify-between p-3">
                            <FieldTitle>"Allow data collection"</FieldTitle>
                            <Switch />
                        </FieldLabel>
                    </Field>
                </FieldGroup>
            </FramePanel>
        </Frame>
    }
}
