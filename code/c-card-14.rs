use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CCard14() -> impl IntoView {
    view! {
        <Card class="mx-auto w-full max-w-xs overflow-hidden p-0">
            <CardContent class="flex flex-col items-center p-0">
                <div class="flex w-full flex-col items-center justify-center bg-linear-to-b from-fuchsia-50/80 to-transparent py-12">
                    <div class="relative mb-6">
                        <div class="absolute inset-0 scale-150 rounded-full bg-fuchsia-400/10 blur-2xl" />
                        <Icon icon=lucide::SQUARE_TERMINAL_ICON decorative=false attr:aria-hidden="true" class="relative size-16 text-fuchsia-600" stroke_width="1.5" />
                    </div>
                    <h3 class="text-foreground text-lg font-semibold">"Deployment Successful"</h3>
                    <p class="text-muted-foreground text-sm">"Your app is now live"</p>
                </div>
                <div class="w-full space-y-1 px-4 pb-6">
                    <div class=cn!("rounded-lg flex items-center justify-between px-3 py-2.5", "bg-muted/40")>
                        <span class="text-foreground text-sm font-medium">"Environment"</span>
                        <span class="text-muted-foreground text-sm">"Production"</span>
                    </div>
                    <div class=cn!("rounded-lg flex items-center justify-between px-3 py-2.5")>
                        <span class="text-foreground text-sm font-medium">"Region"</span>
                        <span class="text-muted-foreground text-sm">"us-east-1"</span>
                    </div>
                    <div class=cn!("rounded-lg flex items-center justify-between px-3 py-2.5", "bg-muted/40")>
                        <span class="text-foreground text-sm font-medium">"Version"</span>
                        <span class="text-muted-foreground text-sm">"v2.4.0"</span>
                    </div>
                    <div class=cn!("rounded-lg flex items-center justify-between px-3 py-2.5")>
                        <span class="text-foreground text-sm font-medium">"Status"</span>
                        <span class="text-muted-foreground text-sm">"Healthy"</span>
                    </div>
                </div>
            </CardContent>
        </Card>
    }
}
