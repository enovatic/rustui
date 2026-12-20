use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CCollapsible1() -> impl IntoView {
    view! {
        <div class="h-48 w-full max-w-xs">
            <Collapsible class="flex w-full flex-col gap-2">
                <div class="flex items-center justify-between gap-4 px-2">
                    <h4 class="text-sm font-semibold">"Order #4189"</h4>
                    <CollapsibleTrigger render=button_as(ButtonVariant::Ghost, ButtonSize::Icon).with_class("size-8")>
                        <Icon icon=lucide::CHEVRONS_UP_DOWN_ICON decorative=false attr:aria-hidden="true" class="size-4" />
                        <span class="sr-only">"Toggle details"</span>
                    </CollapsibleTrigger>
                </div>
                <div class="bg-muted/30 rounded-lg flex items-center justify-between border px-3 py-2 text-sm">
                    <span class="text-muted-foreground">"Status"</span>
                    <Badge variant=BadgeVariant::SuccessLight>"Shipped"</Badge>
                </div>
                <CollapsibleContent class="flex flex-col gap-2">
                    <div class="rounded-lg border px-3 py-2 text-sm">
                        <p class="font-medium">"Shipping address"</p>
                        <p class="text-muted-foreground">"100 Market St, San Francisco"</p>
                    </div>
                    <div class="rounded-lg border px-3 py-2 text-sm">
                        <p class="font-medium">"Items"</p>
                        <p class="text-muted-foreground">"2x Studio Headphones"</p>
                    </div>
                </CollapsibleContent>
            </Collapsible>
        </div>
    }
}
