use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CInputGroup40() -> impl IntoView {
    let visibility = RwSignal::new("Private".to_string());
    view! {
        <Field class="max-w-sm">
            <InputGroup>
                <InputGroupAddon align=InputGroupAddonAlign::InlineStart>
                    <Icon icon=lucide::LINK_ICON decorative=false class="size-4 opacity-60" attr:aria-hidden="true" />
                </InputGroupAddon>
                <InputGroupInput attr:value="agentflow.ai/runbooks/q2-review" attr:aria-label="Share link" />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd class="gap-1">
                    <DropdownMenu>
                        <DropdownMenuTrigger render=input_group_button_as(ButtonVariant::Ghost, InputGroupButtonSize::Xs).with_class("gap-1.5").attr("aria-label", "Select visibility")>
                            {move || visibility.get()}
                            <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false class="size-3 opacity-60" attr:aria-hidden="true" />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent align=Align::End class="w-28">
                            <DropdownMenuGroup>
                                <DropdownMenuItem>"Private"</DropdownMenuItem>
                                <DropdownMenuItem>"Team"</DropdownMenuItem>
                                <DropdownMenuItem>"Public"</DropdownMenuItem>
                            </DropdownMenuGroup>
                        </DropdownMenuContent>
                    </DropdownMenu>
                    <InputGroupButton variant=ButtonVariant::Ghost size=InputGroupButtonSize::IconXs attr:aria-label="Copy link">
                        <Icon icon=lucide::COPY_ICON decorative=false attr:aria-hidden="true" />
                    </InputGroupButton>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
