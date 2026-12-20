use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CInputGroup27() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <ButtonGroup>
                <ButtonGroupText>"https://"</ButtonGroupText>
                <InputGroup>
                    <InputGroupInput attr:placeholder="example" />
                    <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                        <Icon icon=lucide::INFO_ICON class="text-muted-foreground size-4" />
                    </InputGroupAddon>
                </InputGroup>
                <ButtonGroupText>".com"</ButtonGroupText>
            </ButtonGroup>
        </Field>
    }
}
