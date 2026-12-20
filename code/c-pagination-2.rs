use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CPagination2() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent>
                <PaginationItem>
                    <PaginationLink href="#" attr:aria-label="Go to previous page" size=ButtonSize::Icon>
                        <Icon icon=lucide::CHEVRON_LEFT_ICON class="size-4" />
                    </PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#">"1"</PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" is_active=true>"2"</PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#">"3"</PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" attr:aria-label="Go to next page" size=ButtonSize::Icon>
                        <Icon icon=lucide::CHEVRON_RIGHT_ICON class="size-4" />
                    </PaginationLink>
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
