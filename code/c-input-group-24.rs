use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CInputGroup24() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupInput attr:value="reui_dev" />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    <div class="flex size-4 items-center justify-center rounded-full bg-emerald-500">
                        <Icon icon=lucide::CHECK_ICON class="size-3 text-white" />
                    </div>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
