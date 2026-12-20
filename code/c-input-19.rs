use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CInput19() -> impl IntoView {
    let is_visible = RwSignal::new(false);
    view! {
        <Field class="w-full max-w-xs">
            <div class="flex items-center justify-between">
                <FieldLabel html_for="password-link">"Password"</FieldLabel>
                <a href="#" class="text-primary text-xs font-medium hover:underline">"Forgot password?"</a>
            </div>
            <div class="relative">
                <Input attr:id="password-link" r#type=Signal::derive(move || if is_visible.get() { "text".to_string() } else { "password".to_string() }) class="pe-9" />
                <button aria-label=move || if is_visible.get() { "Hide password" } else { "Show password" } aria-pressed=move || is_visible.get().to_string() class="text-muted-foreground/80 hover:text-foreground focus-visible:border-ring focus-visible:ring-ring/50 absolute inset-y-0 end-0 flex h-full w-9 items-center justify-center rounded-e-md transition-[color,box-shadow] outline-none focus:z-10 focus-visible:ring-[3px] disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50" on:click=move |_| is_visible.set(!is_visible.get()) type="button">
                    {move || if is_visible.get() { view! {
                                <Icon icon=lucide::EYE_OFF_ICON decorative=false attr:aria-hidden="true" />
                        }.into_any() } else { view! {
                                <Icon icon=lucide::EYE_ICON decorative=false attr:aria-hidden="true" />
                    }.into_any() }}
                </button>
            </div>
        </Field>
    }
}
