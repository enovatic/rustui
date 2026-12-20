use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CPagination4() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent>
                <PaginationItem>
                    <PaginationPrevious href="#" class="rounded-full" />
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" class="rounded-full">"1"</PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" is_active=true class=cn!("rounded-full")>"2"</PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" class="rounded-full">"3"</PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationNext href="#" class="rounded-full" />
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
