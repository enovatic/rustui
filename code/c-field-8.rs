use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CField8() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <FieldGroup>
                <FieldSet>
                    <FieldLegend variant=FieldLegendVariant::Label>"Access Permissions"</FieldLegend>
                    <FieldDescription>"Configure what this role can access."</FieldDescription>
                    <FieldGroup class="gap-4">
                        <Field orientation=FieldOrientation::Horizontal>
                            <Checkbox id="perm-read" default_checked=true />
                            <FieldContent>
                                <FieldTitle>"Read"</FieldTitle>
                                <FieldDescription>
                                    "View resources and data. Cannot make changes."
                                </FieldDescription>
                            </FieldContent>
                        </Field>
                        <Field orientation=FieldOrientation::Horizontal>
                            <Checkbox id="perm-write" default_checked=true />
                            <FieldContent>
                                <FieldTitle>"Write"</FieldTitle>
                                <FieldDescription>
                                    "Create and edit resources. Requires read access."
                                </FieldDescription>
                            </FieldContent>
                        </Field>
                        <Field orientation=FieldOrientation::Horizontal>
                            <Checkbox id="perm-delete" />
                            <FieldContent>
                                <FieldTitle>"Delete"</FieldTitle>
                                <FieldDescription>
                                    "Permanently remove resources. This action is irreversible."
                                </FieldDescription>
                            </FieldContent>
                        </Field>
                        <Field orientation=FieldOrientation::Horizontal>
                            <Checkbox id="perm-admin" disabled=true />
                            <FieldContent>
                                <FieldTitle>"Admin"</FieldTitle>
                                <FieldDescription>
                                    "Full access to all settings. Only available to owners."
                                </FieldDescription>
                            </FieldContent>
                        </Field>
                    </FieldGroup>
                </FieldSet>
            </FieldGroup>
        </div>
    }
}
