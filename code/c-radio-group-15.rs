use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CRadioGroup15() -> impl IntoView {
    view! {
        <RadioGroup default_value="stable" class="w-fit">
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem value="stable" id="ch-stable" />
                <div class="flex items-center gap-2">
                    <FieldLabel html_for="ch-stable">"Stable"</FieldLabel>
                    <ShadcnBadge variant=ShadcnBadgeVariant::Secondary class="h-4.5 rounded-full px-1.5 text-[10px] tracking-wider uppercase">
                        "Recommended"
                    </ShadcnBadge>
                </div>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem value="beta" id="ch-beta" />
                <div class="flex items-center gap-2">
                    <FieldLabel html_for="ch-beta">"Beta"</FieldLabel>
                    <ShadcnBadge class="h-4.5 rounded-full px-1.5 text-[10px] tracking-wider uppercase">
                        "New"
                    </ShadcnBadge>
                </div>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem value="canary" id="ch-canary" />
                <FieldLabel html_for="ch-canary">"Canary"</FieldLabel>
            </Field>
        </RadioGroup>
    }
}
