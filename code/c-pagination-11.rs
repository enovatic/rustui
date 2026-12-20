use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CPagination11() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent class="rounded-md gap-0 overflow-hidden border">
                <PaginationItem>
                    <PaginationLink href="#" size=ButtonSize::Icon attr:aria-label="Go to previous page" class="border-border rounded-none border-0 border-e">
                        <Icon icon=lucide::CHEVRON_LEFT_ICON />
                    </PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" is_active=false class="data-[active=true]:bg-muted border-border rounded-none border-0 border-e">
                        "1"
                    </PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" is_active=false class="data-[active=true]:bg-muted border-border rounded-none border-0 border-e">
                        "2"
                    </PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" is_active=true class="data-[active=true]:bg-muted border-border rounded-none border-0 border-e">
                        "3"
                    </PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" is_active=false class="data-[active=true]:bg-muted border-border rounded-none border-0 border-e">
                        "4"
                    </PaginationLink>
                </PaginationItem>
                <PaginationItem class="border-border border-0 border-e">
                    <PaginationEllipsis />
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" size=ButtonSize::Icon attr:aria-label="Go to next page" class="rounded-none border-0">
                        <Icon icon=lucide::CHEVRON_RIGHT_ICON />
                    </PaginationLink>
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
