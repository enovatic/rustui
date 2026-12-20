use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CInputGroup18() -> impl IntoView {
    let model = RwSignal::new("GPT-4o".to_string());
    view! {
        <Field class="max-w-xs">
            <InputGroup>
                <InputGroupTextarea attr:placeholder="Ask AI anything..." class="min-h-24 pb-12" />
                <InputGroupAddon align=InputGroupAddonAlign::BlockEnd>
                    <div class="flex items-center gap-1">
                        <InputGroupButton variant=ButtonVariant::Ghost size=InputGroupButtonSize::IconXs>
                            <Icon icon=lucide::PLUS_ICON class="size-4" />
                        </InputGroupButton>
                        <InputGroupButton variant=ButtonVariant::Ghost size=InputGroupButtonSize::IconXs>
                            <Icon icon=lucide::MIC_ICON class="size-4" />
                        </InputGroupButton>
                        <InputGroupButton variant=ButtonVariant::Ghost class="h-7 px-2 text-xs">
                            <Icon icon=lucide::GLOBE_ICON class="mr-1 size-3.5" />
                            "Search"
                        </InputGroupButton>
                        <DropdownMenu>
                            <DropdownMenuTrigger render=input_group_button_as(ButtonVariant::Ghost, InputGroupButtonSize::Xs).with_class("h-7 px-2 text-xs")>
                                <Kbd class="border-border rounded-sm border">"Σ"</Kbd>
                                {move || model.get()}
                                <Icon icon=lucide::CHEVRON_DOWN_ICON class="ml-1 size-3.5 opacity-60" />
                            </DropdownMenuTrigger>
                            <DropdownMenuContent align=Align::Start class="min-w-32">
                                <DropdownMenuItem on:click=move |_| model.set("GPT-4o".to_string())>
                                    "GPT-4o"
                                </DropdownMenuItem>
                                <DropdownMenuItem on:click=move |_| model.set("GPT-4".to_string())>
                                    "GPT-4"
                                </DropdownMenuItem>
                                <DropdownMenuItem on:click=move |_| model.set("Claude 3.5".to_string())>
                                    "Claude 3.5"
                                </DropdownMenuItem>
                            </DropdownMenuContent>
                        </DropdownMenu>
                    </div>
                    <InputGroupButton variant=ButtonVariant::Default size=InputGroupButtonSize::IconXs class="ml-auto">
                        <Icon icon=lucide::ARROW_UP_ICON class="size-4" />
                    </InputGroupButton>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
