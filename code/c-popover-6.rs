use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CPopover6() -> impl IntoView {
    view! {
        <div class="flex min-h-[100px] items-center justify-center">
            <Popover>
                <PopoverTrigger render=button_as(ButtonVariant::Outline, ButtonSize::Default).with_class("h-auto justify-start py-1.5")>
                    <Avatar class="size-8">
                        <AvatarImage src="https://images.unsplash.com/photo-1539571696357-5a69c17a67c6?w=96&h=96&dpr=2&q=80" alt="Marcus Chen" />
                        <AvatarFallback>"MC"</AvatarFallback>
                    </Avatar>
                    <div class="space-y-0.5 text-left">
                        <p class="leading-none font-medium">"Marcus Chen"</p>
                        <p class="text-muted-foreground">"@mchen_design"</p>
                    </div>
                </PopoverTrigger>
                <PopoverContent class="w-64">
                    <div class="flex flex-col gap-2.5">
                        <div class="flex items-start justify-between">
                            <Avatar class="size-12">
                                <AvatarImage src="https://images.unsplash.com/photo-1539571696357-5a69c17a67c6?w=112&h=112&dpr=2&q=80" alt="Marcus Chen" />
                                <AvatarFallback>"MC"</AvatarFallback>
                            </Avatar>
                            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline>"Follow"</Button>
                        </div>
                        <div class="space-y-1">
                            <h4 class="leading-none font-semibold">"Marcus Chen"</h4>
                            <p class="text-muted-foreground">"@mchen_design"</p>
                        </div>
                        <p class="leading-relaxed">"Product Designer specializing in design systems."</p>
                        <div class="flex items-center gap-4">
                            <div class="flex items-center gap-1">
                                <span class="font-semibold tabular-nums">"1.2k"</span>
                                <span class="text-muted-foreground">"Followers"</span>
                            </div>
                            <div class="flex items-center gap-1">
                                <span class="font-semibold tabular-nums">"482"</span>
                                <span class="text-muted-foreground">"Following"</span>
                            </div>
                        </div>
                    </div>
                </PopoverContent>
            </Popover>
        </div>
    }
}
