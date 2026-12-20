use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CInputGroup35() -> impl IntoView {
    let show_password = RwSignal::new(false);
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupAddon>
                    <Icon icon=lucide::LOCK_ICON class="text-muted-foreground size-4" />
                </InputGroupAddon>
                <InputGroupInput r#type=Signal::derive(move || if show_password.get() { "text".to_string() } else { "password".to_string() }) attr:placeholder="Enter password" />
                <InputGroupButton variant=ButtonVariant::Ghost on:click=move |_| show_password.set(!show_password.get())>
                    {move || if show_password.get() { view! {
                                <Icon icon=lucide::EYE_OFF_ICON class="text-muted-foreground size-4" />
                        }.into_any() } else { view! {
                                <Icon icon=lucide::EYE_ICON class="text-muted-foreground size-4" />
                    }.into_any() }}
                </InputGroupButton>
            </InputGroup>
        </Field>
    }
}
