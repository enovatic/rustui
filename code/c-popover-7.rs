use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CPopover7() -> impl IntoView {
    view! {
        <div class="flex min-h-[100px] items-center justify-center">
            <Popover>
                <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("gap-2")>
                    <Icon icon=lucide::SPARKLES_ICON />
                    "AI Assistant"
                </PopoverTrigger>
                <PopoverContent class="w-80 gap-0 overflow-hidden p-0" align=Align::Center>
                    <div class="bg-primary/5 border-primary/10 border-b p-2">
                        <div class="text-primary flex items-center gap-2 font-semibold">
                            <Icon icon=lucide::SPARKLES_ICON class="size-4" />
                            <span>"Smart Suggestions"</span>
                        </div>
                    </div>
                    <div class="space-y-3 p-2">
                        <p class="text-muted-foreground leading-relaxed">
                            "Our AI analyzes your workflow to provide tailored recommendations. It helps you automate repetitive tasks and optimizes your design process in real-time."
                        </p>
                        <div class="grid grid-cols-2 items-center gap-2">
                            <Button size=ButtonSize::Sm>"Enable AI"</Button>
                            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline>"Learn more"</Button>
                        </div>
                    </div>
                </PopoverContent>
            </Popover>
        </div>
    }
}
