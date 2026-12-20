use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CInputGroup11() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <InputGroup>
                <InputGroupInput attr:value="https://reui.com/share" attr:readonly="" />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    <InputGroupButton variant=ButtonVariant::Ghost size=InputGroupButtonSize::IconXs on:click=move |_| { toast::success("Copied to clipboard").show(); }>
                        <Icon icon=lucide::COPY_ICON class="size-4" />
                    </InputGroupButton>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
