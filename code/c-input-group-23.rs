use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CInputGroup23() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupAddon>
                    <Icon icon=lucide::SPARKLES_ICON class="text-emerald-500" />
                </InputGroupAddon>
                <InputGroupInput attr:placeholder="Ask AI to generate..." />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    <KbdGroup>
                        <Kbd>
                            <Icon icon=lucide::COMMAND_ICON class="size-3" />
                        </Kbd>
                        <Kbd>"Enter"</Kbd>
                    </KbdGroup>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
