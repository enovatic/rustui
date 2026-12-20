use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CPopover3() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Popover>
                <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                    "Open Popover"
                </PopoverTrigger>
                <PopoverContent class="w-64" align=Align::Start>
                    <PopoverHeader>
                        <PopoverTitle>"Dimensions"</PopoverTitle>
                        <PopoverDescription>"Set the dimensions for the layer."</PopoverDescription>
                    </PopoverHeader>
                    <FieldGroup class="gap-2">
                        <Field orientation=FieldOrientation::Horizontal>
                            <FieldLabel html_for="width" class="w-1/2">"Width"</FieldLabel>
                            <Input attr:id="width" attr:value="100%" />
                        </Field>
                        <Field orientation=FieldOrientation::Horizontal>
                            <FieldLabel html_for="height" class="w-1/2">"Height"</FieldLabel>
                            <Input attr:id="height" attr:value="25px" />
                        </Field>
                    </FieldGroup>
                </PopoverContent>
            </Popover>
        </div>
    }
}
