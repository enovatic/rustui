use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CInputGroup21() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupInput attr:placeholder="Component name..." />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    <Icon icon=lucide::STAR_ICON class="text-muted-foreground size-4" />
                    <InputGroupButton size=InputGroupButtonSize::IconXs variant=ButtonVariant::Ghost on:click=move |_| { toast::success("Copied to clipboard").show(); }>
                        <Icon icon=lucide::COPY_ICON class="size-4" />
                    </InputGroupButton>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
