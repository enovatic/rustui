use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CCard17() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs">
            <CardContent class="flex flex-col gap-3">
                <div class="bg-primary rounded-md [&_svg]:text-primary-foreground flex size-11 items-center justify-center [&_svg]:size-5">
                    <Icon icon=lucide::SHOPPING_BAG_ICON decorative=false attr:aria-hidden="true" />
                </div>
                <a href="#" class="text-foreground hover:text-primary block text-sm leading-tight font-medium">
                    "Recent Orders Overview"
                </a>
                <p class="text-muted-foreground text-xs leading-relaxed">
                    "Track and review all recent purchases, updates, and status changes in one place."
                </p>
                <a href="#" class="text-primary inline-flex items-center gap-1 text-xs font-medium hover:underline">
                    "View Orders"
                    <Icon icon=lucide::CHEVRON_RIGHT_ICON decorative=false attr:aria-hidden="true" class="size-2.5 shrink-0" />
                </a>
            </CardContent>
        </Card>
    }
}
