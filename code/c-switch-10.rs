use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSwitch10() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-4">
            <Field orientation=FieldOrientation::Horizontal>
                <Switch id="sw-badge-1" default_checked=true />
                <div class="flex items-center gap-2">
                    <FieldLabel html_for="sw-badge-1">"AI Copilot"</FieldLabel>
                    <ShadcnBadge class="h-4.5 rounded-full px-1.5 text-[10px] tracking-wider uppercase">
                        "New"
                    </ShadcnBadge>
                </div>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <Switch id="sw-badge-2" />
                <div class="flex items-center gap-2">
                    <FieldLabel html_for="sw-badge-2">"Smart suggestions"</FieldLabel>
                    <ShadcnBadge variant=ShadcnBadgeVariant::Secondary class="h-4.5 rounded-full px-1.5 text-[10px] tracking-wider uppercase">
                        "Beta"
                    </ShadcnBadge>
                </div>
            </Field>
        </div>
    }
}
