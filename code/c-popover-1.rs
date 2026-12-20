use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CPopover1() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Popover>
                <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-fit")>
                    "Open Popover"
                </PopoverTrigger>
                <PopoverContent align=Align::Start class="px-3 py-2">
                    <PopoverHeader>
                        <PopoverTitle>"Dimensions"</PopoverTitle>
                        <PopoverDescription>"Set the dimensions for the layer."</PopoverDescription>
                    </PopoverHeader>
                </PopoverContent>
            </Popover>
        </div>
    }
}
