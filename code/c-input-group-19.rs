use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CInputGroup19() -> impl IntoView {
    let model = RwSignal::new("GPT-4o".to_string());
    view! {
        <Field class="max-w-xs">
            <InputGroup class="bg-background">
                <InputGroupAddon align=InputGroupAddonAlign::BlockStart class="gap-2 px-3 pt-3">
                    <InputGroupButton variant=ButtonVariant::Outline size=InputGroupButtonSize::IconXs>
                        <Icon icon=lucide::AT_SIGN_ICON class="size-3.5" />
                    </InputGroupButton>
                    <InputGroupButton variant=ButtonVariant::Outline>
                        <Icon icon=lucide::PAPERCLIP_ICON class="size-3.5 not-only:rotate-45" />
                        "1"
                    </InputGroupButton>
                    <InputGroupButton variant=ButtonVariant::Outline>
                        <Icon icon=lucide::FILE_TEXT_ICON class="size-3.5 not-only:rotate-45" />
                        "1 Tab"
                    </InputGroupButton>
                </InputGroupAddon>
                <InputGroupTextarea attr:placeholder="Plan, search, build anything" class="min-h-24 border-none py-4 shadow-none focus-visible:ring-0" />
                <InputGroupAddon align=InputGroupAddonAlign::BlockEnd class="px-3 pb-3">
                    <DropdownMenu>
                        <DropdownMenuTrigger render=input_group_button_as(ButtonVariant::Secondary, InputGroupButtonSize::Sm)>
                            {move || model.get()}
                            <Icon icon=lucide::CHEVRON_DOWN_ICON />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent align=Align::Start>
                            <DropdownMenuItem on:click=move |_| model.set("GPT-4o".to_string())>
                                "GPT-4o"
                            </DropdownMenuItem>
                            <DropdownMenuItem on:click=move |_| model.set("Claude 3.5 Sonnet".to_string())>
                                "Claude 3.5 Sonnet"
                            </DropdownMenuItem>
                        </DropdownMenuContent>
                    </DropdownMenu>
                    <div class="ml-auto flex items-center gap-2">
                        <InputGroupButton variant=ButtonVariant::Secondary size=InputGroupButtonSize::IconSm>
                            <Icon icon=lucide::IMAGE_ICON class="text-muted-foreground" />
                        </InputGroupButton>
                        <InputGroupButton variant=ButtonVariant::Default size=InputGroupButtonSize::IconSm>
                            <Icon icon=lucide::CORNER_DOWN_LEFT_ICON />
                        </InputGroupButton>
                    </div>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
