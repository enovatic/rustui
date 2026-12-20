use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CSwitch12() -> impl IntoView {
    view! {
        <div class="mx-auto w-full max-w-xs">
            <FieldLabel html_for="sw-danger">
                <Field orientation=FieldOrientation::Horizontal>
                    <FieldContent>
                        <FieldTitle class="text-destructive">"Delete all data on sign out"</FieldTitle>
                        <FieldDescription>
                            "When enabled, all local data will be permanently removed when you sign out. This action cannot be undone."
                        </FieldDescription>
                    </FieldContent>
                    <Switch id="sw-danger" class="data-checked:bg-destructive" />
                </Field>
            </FieldLabel>
        </div>
    }
}
