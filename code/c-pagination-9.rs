use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CPagination9() -> impl IntoView {
    view! {
        <Pagination class="w-full max-w-xs">
            <PaginationContent class="w-full justify-between">
                <PaginationItem>
                    <span class="text-muted-foreground text-xs">
                        "Page "
                        <span class="text-foreground font-medium">"1"</span>
                        " of"
                        {" "}
                        <span class="text-foreground font-medium">"10"</span>
                    </span>
                </PaginationItem>
                <PaginationItem class="flex gap-1">
                    <PaginationPrevious href="#" />
                    <PaginationNext href="#" />
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
