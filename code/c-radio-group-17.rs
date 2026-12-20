use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CRadioGroup17() -> impl IntoView {
    view! {
        <RadioGroup default_value="pro" class="w-full max-w-xs">
            <FieldLabel html_for="free">
                <Field orientation=FieldOrientation::Horizontal>
                    <RadioGroupItem value="free" id="free" />
                    <FieldContent>
                        <FieldTitle class="flex items-center justify-between">
                            <span>"Free"</span>
                            <span class="text-sm font-semibold">
                                "$0"
                                {"/mo"}
                            </span>
                        </FieldTitle>
                        <FieldDescription>"For personal projects and experiments."</FieldDescription>
                    </FieldContent>
                </Field>
            </FieldLabel>
            <FieldLabel html_for="pro">
                <Field orientation=FieldOrientation::Horizontal>
                    <RadioGroupItem value="pro" id="pro" />
                    <FieldContent>
                        <FieldTitle class="flex items-center justify-between">
                            <span>"Pro"</span>
                            <span class="text-sm font-semibold">
                                "$19"
                                {"/mo"}
                            </span>
                        </FieldTitle>
                        <FieldDescription>"For professionals and small teams."</FieldDescription>
                    </FieldContent>
                </Field>
            </FieldLabel>
            <FieldLabel html_for="enterprise">
                <Field orientation=FieldOrientation::Horizontal>
                    <RadioGroupItem value="enterprise" id="enterprise" />
                    <FieldContent>
                        <FieldTitle class="flex items-center justify-between">
                            <span>"Enterprise"</span>
                            <span class="text-sm font-semibold">
                                "$49"
                                {"/mo"}
                            </span>
                        </FieldTitle>
                        <FieldDescription>"For organizations with advanced needs."</FieldDescription>
                    </FieldContent>
                </Field>
            </FieldLabel>
        </RadioGroup>
    }
}
