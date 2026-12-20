use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCheckbox22() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-4">
            <Field orientation=FieldOrientation::Horizontal class="w-auto">
                <Checkbox id="badge-1" default_checked=true />
                <div class="flex items-center gap-2">
                    <FieldLabel html_for="badge-1">"AI-powered suggestions"</FieldLabel>
                    <ShadcnBadge class="h-4.5 rounded-full px-1.5 text-[10px] tracking-wider uppercase">
                        "New"
                    </ShadcnBadge>
                </div>
            </Field>
            <Field orientation=FieldOrientation::Horizontal class="w-auto">
                <Checkbox id="badge-2" />
                <div class="flex items-center gap-2">
                    <FieldLabel html_for="badge-2">"Beta feature access"</FieldLabel>
                    <ShadcnBadge variant=ShadcnBadgeVariant::Secondary class="h-4.5 rounded-full px-1.5 text-[10px] tracking-wider uppercase">
                        "Beta"
                    </ShadcnBadge>
                </div>
            </Field>
        </div>
    }
}
