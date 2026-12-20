use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CInputGroup14() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <InputGroup>
                <InputGroupInput r#type="number" attr:value="5000" />
                <InputGroupAddon align=InputGroupAddonAlign::InlineEnd>
                    <TooltipProvider>
                        <Tooltip>
                            <TooltipTrigger render=input_group_button_as(ButtonVariant::Ghost, InputGroupButtonSize::IconXs)>
                                <Icon icon=lucide::INFO_ICON />
                            </TooltipTrigger>
                            <TooltipContent>"Monthly request limit"</TooltipContent>
                        </Tooltip>
                    </TooltipProvider>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
