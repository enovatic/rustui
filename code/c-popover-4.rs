use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CPopover4() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center gap-2">
            <Popover>
                <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Sm)>
                    "Start"
                </PopoverTrigger>
                <PopoverContent align=Align::Start class="w-auto">
                    <p>"Aligned to start"</p>
                </PopoverContent>
            </Popover>
            <Popover>
                <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Sm)>
                    "Center"
                </PopoverTrigger>
                <PopoverContent align=Align::Center class="w-auto">
                    <p>"Aligned to center"</p>
                </PopoverContent>
            </Popover>
            <Popover>
                <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Sm)>
                    "End"
                </PopoverTrigger>
                <PopoverContent align=Align::End class="w-auto">
                    <p>"Aligned to end"</p>
                </PopoverContent>
            </Popover>
        </div>
    }
}
