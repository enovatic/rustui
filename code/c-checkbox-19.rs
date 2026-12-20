use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CCheckbox19() -> impl IntoView {
    view! {
        <Field class="w-auto">
            <Field orientation=FieldOrientation::Horizontal>
                <Checkbox id="checkbox-badge-1" />
                <div class="flex items-center gap-3">
                    <FieldLabel html_for="checkbox-badge-1">"AI-powered suggestions"</FieldLabel>
                    <Badge class="rounded-full uppercase" size=BadgeSize::Sm>"New"</Badge>
                </div>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <Checkbox id="checkbox-badge-2" />
                <div class="flex items-center gap-3">
                    <FieldLabel html_for="checkbox-badge-2">"Beta feature access"</FieldLabel>
                    <Badge variant=BadgeVariant::Secondary class="rounded-full uppercase" size=BadgeSize::Sm>
                        "Beta"
                    </Badge>
                </div>
            </Field>
        </Field>
    }
}
