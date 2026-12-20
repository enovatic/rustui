use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CField5() -> impl IntoView {
    let cpu_limit = RwSignal::new(vec![75.0]);
    view! {
        <div class="mx-auto w-full max-w-xs">
            <FieldGroup>
                <Field orientation=FieldOrientation::Horizontal>
                    <FieldContent>
                        <FieldTitle>"High Performance Mode"</FieldTitle>
                        <FieldDescription>"Prioritize speed over battery life for intensive tasks."</FieldDescription>
                    </FieldContent>
                    <Switch id="high-performance" default_checked=true />
                </Field>
                <Field>
                    <div class="flex items-center justify-between">
                        <FieldLabel html_for="cpu-allocation">"CPU Allocation"</FieldLabel>
                        <span class="text-muted-foreground text-xs font-medium">
                            {move || cpu_limit.with(|limit| limit[0])} "%"
                        </span>
                    </div>
                    <Slider
                        id="cpu-allocation"
                        value=cpu_limit
                        on_value_change=move |next| cpu_limit.set(next)
                        max=100.0
                        step=5.0
                    />
                    <FieldDescription>"Limit the maximum CPU resources used by the application."</FieldDescription>
                </Field>
            </FieldGroup>
        </div>
    }
}
