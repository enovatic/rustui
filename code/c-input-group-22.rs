use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CInputGroup22() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <InputGroup class="gap-0">
                <InputGroupAddon>
                    <Popover>
                        <PopoverTrigger render=input_group_button_as(ButtonVariant::Ghost, InputGroupButtonSize::IconXs).with_class("cursor-help")>
                            <Icon icon=lucide::SHIELD_CHECK_ICON class="text-emerald-500" />
                        </PopoverTrigger>
                        <PopoverContent align=Align::Start class="w-72">
                            <PopoverHeader>
                                <PopoverTitle>"Secure Connection"</PopoverTitle>
                                <PopoverDescription>
                                    "Your data is encrypted end-to-end using industry-standard protocols."
                                </PopoverDescription>
                            </PopoverHeader>
                        </PopoverContent>
                    </Popover>
                </InputGroupAddon>
                <InputGroupInput attr:value="https://reui.com" class="pl-0.5!" attr:readonly="" />
            </InputGroup>
        </Field>
    }
}
