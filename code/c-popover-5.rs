use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CPopover5() -> impl IntoView {
    view! {
        <div class="flex items-center justify-center">
            <Dialog>
                <DialogTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default)>
                    "Open Dialog"
                </DialogTrigger>
                <DialogContent class="p-4">
                    <DialogHeader>
                        <DialogTitle>"Popover Example"</DialogTitle>
                        <DialogDescription>"Click the button below to see the popover."</DialogDescription>
                    </DialogHeader>
                    <Popover>
                        <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("w-fit")>
                            "Open Popover"
                        </PopoverTrigger>
                        <PopoverContent align=Align::Start class="w-auto">
                            <PopoverHeader>
                                <PopoverTitle>"Popover in Dialog"</PopoverTitle>
                                <PopoverDescription>
                                    "This popover appears inside a dialog. Click the button to open it."
                                </PopoverDescription>
                            </PopoverHeader>
                        </PopoverContent>
                    </Popover>
                </DialogContent>
            </Dialog>
        </div>
    }
}
