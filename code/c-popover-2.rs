use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CPopover2() -> impl IntoView {
    view! {
        <div class="grid grid-cols-3 gap-2">
            <Popover>
                <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full capitalize")>
                    "inline start"
                </PopoverTrigger>
                <PopoverContent side=Side::InlineStart class="w-40">
                    <p>
                        "Popover on "
                        {"inline start"}
                    </p>
                </PopoverContent>
            </Popover>
            <Popover>
                <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full capitalize")>
                    "left"
                </PopoverTrigger>
                <PopoverContent side=Side::Left class="w-40">
                    <p>
                        "Popover on "
                        {"left"}
                    </p>
                </PopoverContent>
            </Popover>
            <Popover>
                <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full capitalize")>
                    "top"
                </PopoverTrigger>
                <PopoverContent side=Side::Top class="w-40">
                    <p>
                        "Popover on "
                        {"top"}
                    </p>
                </PopoverContent>
            </Popover>
            <Popover>
                <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full capitalize")>
                    "bottom"
                </PopoverTrigger>
                <PopoverContent side=Side::Bottom class="w-40">
                    <p>
                        "Popover on "
                        {"bottom"}
                    </p>
                </PopoverContent>
            </Popover>
            <Popover>
                <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full capitalize")>
                    "right"
                </PopoverTrigger>
                <PopoverContent side=Side::Right class="w-40">
                    <p>
                        "Popover on "
                        {"right"}
                    </p>
                </PopoverContent>
            </Popover>
            <Popover>
                <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-full capitalize")>
                    "inline end"
                </PopoverTrigger>
                <PopoverContent side=Side::InlineEnd class="w-40">
                    <p>
                        "Popover on "
                        {"inline end"}
                    </p>
                </PopoverContent>
            </Popover>
        </div>
    }
}
