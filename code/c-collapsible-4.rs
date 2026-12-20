use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CCollapsible4() -> impl IntoView {
    view! {
        <div class="h-72 w-full max-w-xs">
            <Collapsible class="relative">
                <Card>
                    <CardHeader class="flex items-center justify-between">
                        <CardTitle class="text-sm">"3 days remaining in cycle"</CardTitle>
                        <CardAction>
                            <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Billing"</Button>
                        </CardAction>
                    </CardHeader>
                    <CardContent>
                        <div class="bg-muted/60 border-border rounded-lg space-y-2 border p-3">
                            <div class="flex justify-between text-sm font-medium">
                                <span>"$18.08 / $20"</span>
                                <span>"$200"</span>
                            </div>
                            <Progress value=90.0 class="**:data-[slot=progress-track]:bg-primary/20 **:data-[slot=progress-track]:h-1.5" />
                        </div>
                        <CollapsibleContent class="h-(--collapsible-panel-height) overflow-hidden transition-[height] duration-200 ease-out data-ending-style:h-0 data-starting-style:h-0 motion-reduce:transition-none">
                            <div class="flex flex-col gap-2.5 pt-6">
                                <div class="flex justify-between text-xs">
                                    <span class="text-muted-foreground font-medium">"Requests"</span>
                                    <span class="font-medium">"$210.84"</span>
                                </div>
                                <div class="flex justify-between text-xs">
                                    <span class="text-muted-foreground font-medium">"Active CPU"</span>
                                    <span class="font-medium">"$21.95"</span>
                                </div>
                                <div class="flex justify-between text-xs">
                                    <span class="text-muted-foreground font-medium">"Events"</span>
                                    <span class="font-medium">"$21.20"</span>
                                </div>
                                <div class="flex justify-between text-xs">
                                    <span class="text-muted-foreground font-medium">"Storage Usage"</span>
                                    <span class="font-medium">"$20.45"</span>
                                </div>
                            </div>
                        </CollapsibleContent>
                    </CardContent>
                </Card>
                <div class="absolute -bottom-3.5 left-1/2 -translate-x-1/2">
                    <CollapsibleTrigger render=button_as(ButtonVariant::Outline, ButtonSize::IconSm).with_class("bg-background! rounded-full shadow-sm")>
                        <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false attr:aria-hidden="true" class="size-3.5 transition-transform in-aria-expanded:rotate-180" />
                        <span class="sr-only">"Toggle details"</span>
                    </CollapsibleTrigger>
                </div>
            </Collapsible>
        </div>
    }
}
