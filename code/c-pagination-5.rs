use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CPagination5() -> impl IntoView {
    view! {
        <Pagination class="w-full max-w-xs">
            <PaginationContent class="justify-between gap-4">
                <PaginationItem class="flex items-center gap-1">
                    <PaginationLink href="#" size=ButtonSize::Icon attr:aria-label="Go to previous page">
                        <Icon icon=lucide::CHEVRON_LEFT_ICON class="size-4" />
                    </PaginationLink>
                    <PaginationLink href="#" is_active=true>"1"</PaginationLink>
                    <PaginationLink href="#">"2"</PaginationLink>
                    <PaginationLink href="#">"3"</PaginationLink>
                    <PaginationEllipsis />
                    <PaginationLink href="#" size=ButtonSize::Icon attr:aria-label="Go to next page">
                        <Icon icon=lucide::CHEVRON_RIGHT_ICON class="size-4" />
                    </PaginationLink>
                </PaginationItem>
                <PaginationItem class="flex items-center gap-2">
                    <span class="text-muted-foreground text-sm whitespace-nowrap">"Go to page"</span>
                    <Input r#type="number" attr:min="1" attr:max="10" attr:value="1" class="h-9 w-14 text-center" />
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
