use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CCard18() -> impl IntoView {
    view! {
        <Card class="w-full max-w-xs p-0">
            <CardContent class="p-0">
                <div class="border-b px-4 py-3">
                    <div class="text-muted-foreground flex items-center gap-2 [&_svg]:size-4">
                        <Icon icon=lucide::BOOK_OPEN_ICON decorative=false attr:aria-hidden="true" />
                        <span class="text-foreground text-sm font-medium">"Documentation"</span>
                    </div>
                </div>
                <div class="space-y-3 p-4">
                    <p class="text-muted-foreground text-sm leading-relaxed">
                        "Find guides, API references, and examples to integrate with our platform."
                    </p>
                    <a href="#" class="text-primary inline-flex items-center gap-1 text-xs font-medium hover:underline">
                        <Icon icon=lucide::LINK_ICON decorative=false attr:aria-hidden="true" class="size-2.5 shrink-0" />
                        "View docs"
                    </a>
                </div>
            </CardContent>
        </Card>
    }
}
