use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CPagination8() -> impl IntoView {
    view! {
        <Pagination class="w-full max-w-xs">
            <PaginationContent class="w-full justify-between">
                <PaginationItem>
                    <PaginationLink href="#" size=ButtonSize::Icon attr:aria-label="Go to previous page">
                        <Icon icon=lucide::CHEVRON_LEFT_ICON class="size-4" />
                    </PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <span class="text-muted-foreground text-xs">
                        "Page "
                        <span class="text-foreground font-medium">"1"</span>
                        " of"
                        {" "}
                        <span class="text-foreground font-medium">"10"</span>
                    </span>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" size=ButtonSize::Icon attr:aria-label="Go to next page">
                        <Icon icon=lucide::CHEVRON_RIGHT_ICON class="size-4" />
                    </PaginationLink>
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
