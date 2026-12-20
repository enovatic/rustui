use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CInputGroup26() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupTextarea attr:placeholder="Share your thoughts..." class="min-h-24" />
                <InputGroupAddon align=InputGroupAddonAlign::BlockEnd>
                    <InputGroupButton variant=ButtonVariant::Secondary size=InputGroupButtonSize::Sm>
                        "Cancel"
                    </InputGroupButton>
                    <InputGroupButton variant=ButtonVariant::Default size=InputGroupButtonSize::Sm class="ml-auto">
                        "Post Comment"
                    </InputGroupButton>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
