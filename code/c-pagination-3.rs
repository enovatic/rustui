use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CPagination3() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent>
                <PaginationItem>
                    <PaginationPrevious href="#" />
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" class="hover:border-border hover:border!">"1"</PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" is_active=true>"2"</PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" class="hover:border-border hover:border!">"3"</PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationNext href="#" />
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
