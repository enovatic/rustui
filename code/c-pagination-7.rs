use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CPagination7() -> impl IntoView {
    view! {
        <Pagination class="w-full max-w-xs">
            <PaginationContent class="w-full justify-between">
                <PaginationItem>
                    <PaginationLink href="#" size=ButtonSize::Default class="gap-2">
                        <Icon icon=lucide::ARROW_LEFT_ICON class="size-4" />
                        "Previous"
                    </PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" size=ButtonSize::Default class="gap-2">
                        "Next"
                        <Icon icon=lucide::ARROW_RIGHT_ICON class="size-4" />
                    </PaginationLink>
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
