use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CRadioGroup10() -> impl IntoView {
    view! {
        <Frame class="w-full max-w-xs" spacing=FrameSpacing::Sm>
            <FrameHeader>
                <FrameTitle>"Language"</FrameTitle>
            </FrameHeader>
            <FramePanel class="overflow-hidden p-0!">
                <RadioGroup default_value="en">
                    <FieldGroup class="gap-0">
                        <Field>
                            <FieldLabel class="p-3">
                                <RadioGroupItem value="en" id="lang-en" />
                                <FieldTitle>"English"</FieldTitle>
                            </FieldLabel>
                        </Field>
                        <Separator />
                        <Field>
                            <FieldLabel class="p-3">
                                <RadioGroupItem value="es" id="lang-es" />
                                <FieldTitle>"Spanish"</FieldTitle>
                            </FieldLabel>
                        </Field>
                        <Separator />
                        <Field>
                            <FieldLabel class="p-3">
                                <RadioGroupItem value="fr" id="lang-fr" />
                                <FieldTitle>"French"</FieldTitle>
                            </FieldLabel>
                        </Field>
                        <Separator />
                        <Field>
                            <FieldLabel class="p-3">
                                <RadioGroupItem value="de" id="lang-de" />
                                <FieldTitle>"German"</FieldTitle>
                            </FieldLabel>
                        </Field>
                    </FieldGroup>
                </RadioGroup>
            </FramePanel>
        </Frame>
    }
}
