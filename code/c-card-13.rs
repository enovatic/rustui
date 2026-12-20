use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CCard13() -> impl IntoView {
    let is_open = RwSignal::new(false);
    view! {
        <Card class="relative w-full max-w-md gap-6 overflow-visible pb-1">
            <CardHeader class="flex items-center justify-between">
                <CardTitle>"3 days remaining in cycle"</CardTitle>
                <CardAction>
                    <Button variant=ButtonVariant::Outline size=ButtonSize::Sm>"Billing"</Button>
                </CardAction>
            </CardHeader>
            <CardContent class=Signal::derive(move || cn!("relative space-y-5 overflow-hidden transition-all duration-500 ease-in-out", if is_open.get() { "max-h-[500px]" } else { "max-h-48" }))>
                <div class="bg-muted/60 rounded-lg space-y-3 p-4">
                    <div class="text-muted-foreground flex justify-between text-xs font-medium">
                        <span>"Included Credit"</span>
                        <span>"On-Demand Charges"</span>
                    </div>
                    <div class="flex justify-between text-lg font-bold">
                        <span>"$18.08 / $20"</span>
                        <span>"$0"</span>
                    </div>
                    <Progress value=90.0 class="h-2" />
                </div>
                <div class="flex flex-col gap-4">
                    <div class="flex justify-between text-sm">
                        <span class="text-foreground font-medium">"Requests"</span>
                        <span class="text-muted-foreground">"$210.84"</span>
                    </div>
                    <div class="flex justify-between text-sm">
                        <span class="text-foreground font-medium">"Active CPU"</span>
                        <span class="text-muted-foreground">"$21.95"</span>
                    </div>
                    <div class="flex justify-between text-sm">
                        <span class="text-foreground font-medium">"Events"</span>
                        <span class="text-muted-foreground">"$21.20"</span>
                    </div>
                    <div class="flex justify-between text-sm">
                        <span class="text-foreground font-medium">"Storage Usage"</span>
                        <span class="text-muted-foreground">"$20.45"</span>
                    </div>
                    <div class="flex justify-between text-sm">
                        <span class="text-foreground font-medium">"Bandwidth"</span>
                        <span class="text-muted-foreground">"$0.00"</span>
                    </div>
                </div>
                <div class=move || cn!("from-background pointer-events-none absolute inset-x-0 bottom-0 h-20 rounded-b-lg bg-linear-to-t to-transparent transition-opacity duration-300", if is_open.get() { "opacity-0" } else { "opacity-100" }) />
            </CardContent>
            <div class="absolute -bottom-4 left-1/2 -translate-x-1/2">
                <Button variant=ButtonVariant::Outline size=ButtonSize::IconSm class="bg-background hover:bg-background rounded-full shadow-sm" on:click=move |_| is_open.set(!is_open.get())>
                    <Icon icon=lucide::CHEVRON_DOWN_ICON decorative=false attr:aria-hidden="true" class=Signal::derive(move || cn!("transition-transform duration-300", if is_open.get() { "rotate-180" } else { "" })) />
                    <span class="sr-only">"Toggle card"</span>
                </Button>
            </div>
        </Card>
    }
}
