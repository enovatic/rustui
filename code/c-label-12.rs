use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CLabel12() -> impl IntoView {
    let is_editing = RwSignal::new(false);
    let value = RwSignal::new("My Awesome Project".to_string());
    view! {
        <Field class="w-full max-w-xs">
            <Label html_for="label-inline-edit" class="gap-2">
                "Project Name"
                <Button size=ButtonSize::IconXs variant=ButtonVariant::Ghost on:click=move |_| is_editing.set(!is_editing.get())>
                    {move || if is_editing.get() { view! {
                                <Icon icon=lucide::CHECK_ICON class="size-3.5" />
                        }.into_any() } else { view! {
                                <Icon icon=lucide::PENCIL_ICON class="size-3.5" />
                    }.into_any() }}
                </Button>
            </Label>
            {move || if is_editing.get() { view! {
                        <Input attr:id="label-inline-edit" prop:value=move || value.get() attr:value=move || value.get() on:input=move |ev| value.set(event_target_value(&ev)) attr:autofocus="" />
                }.into_any() } else { view! {
                        <FieldDescription>{move || value.get()}</FieldDescription>
            }.into_any() }}
        </Field>
    }
}
