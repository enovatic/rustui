use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CPagination12() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent class="w-full justify-between">
                <PaginationItem class="flex items-center gap-2">
                    <span class="text-muted-foreground text-sm whitespace-nowrap">"Rows per page"</span>
                    <NativeSelect class="w-18" default_value="25">
                        <NativeSelectOption value="10">"10"</NativeSelectOption>
                        <NativeSelectOption value="25">"25"</NativeSelectOption>
                        <NativeSelectOption value="50">"50"</NativeSelectOption>
                        <NativeSelectOption value="100">"100"</NativeSelectOption>
                    </NativeSelect>
                </PaginationItem>
                <PaginationItem class="flex items-center gap-3">
                    <span class="text-muted-foreground text-sm whitespace-nowrap">"1-25 of 100"</span>
                    <div class="flex gap-1">
                        <PaginationLink href="#" size=ButtonSize::Icon attr:aria-label="Go to first page">
                            <Icon icon=lucide::CHEVRON_FIRST_ICON class="size-4" />
                        </PaginationLink>
                        <PaginationLink href="#" size=ButtonSize::Icon attr:aria-label="Go to previous page">
                            <Icon icon=lucide::CHEVRON_LEFT_ICON class="size-4" />
                        </PaginationLink>
                        <PaginationLink href="#" size=ButtonSize::Icon attr:aria-label="Go to next page">
                            <Icon icon=lucide::CHEVRON_RIGHT_ICON class="size-4" />
                        </PaginationLink>
                        <PaginationLink href="#" size=ButtonSize::Icon attr:aria-label="Go to last page">
                            <Icon icon=lucide::CHEVRON_LAST_ICON class="size-4" />
                        </PaginationLink>
                    </div>
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
