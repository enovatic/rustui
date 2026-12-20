use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CPopover8() -> impl IntoView {
    view! {
        <div class="flex min-h-[100px] items-center justify-center">
            <Popover>
                <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Sm)>
                    "Preview Media"
                </PopoverTrigger>
                <PopoverContent class="w-[320px] gap-0 overflow-hidden p-0" align=Align::End>
                    <div class="bg-muted aspect-video w-full overflow-hidden">
                        <img src="https://picsum.photos/1000/800?grayscale&random=10" alt="Website Template Preview" width="320" height="180" class="h-full w-full object-cover transition-transform duration-500 hover:scale-105" />
                    </div>
                    <div class="space-y-3 p-2">
                        <div class="space-y-1 pt-1">
                            <h4 class="text-sm leading-none font-semibold">"Portfolio Pro"</h4>
                            <p class="text-muted-foreground text-xs">
                                "Premium photography template with dark mode."
                            </p>
                        </div>
                        <div class="grid grid-cols-2 items-center gap-2">
                            <Button size=ButtonSize::Sm class="flex-1">"Install Template"</Button>
                            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline attr:aria-label="View demo in new tab">
                                "Learn more"
                                <Icon icon=lucide::EXTERNAL_LINK_ICON />
                            </Button>
                        </div>
                    </div>
                </PopoverContent>
            </Popover>
        </div>
    }
}
