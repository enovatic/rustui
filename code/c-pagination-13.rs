use leptos::prelude::*;
use rustui::*;
use rustui::icons::lucide;

#[component]
pub fn CPagination13() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent>
                <PaginationItem>
                    <PaginationLink href="#" size=ButtonSize::Icon attr:aria-label="Go to first page">
                        <Icon icon=lucide::CHEVRON_FIRST_ICON class="size-4" />
                    </PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" size=ButtonSize::Icon attr:aria-label="Go to previous page">
                        <Icon icon=lucide::CHEVRON_LEFT_ICON class="size-4" />
                    </PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <NativeSelect class="w-26" default_value="1">
                        <NativeSelectOption value="1">"Page 1"</NativeSelectOption>
                        <NativeSelectOption value="2">"Page 2"</NativeSelectOption>
                        <NativeSelectOption value="3">"Page 3"</NativeSelectOption>
                        <NativeSelectOption value="4">"Page 4"</NativeSelectOption>
                        <NativeSelectOption value="5">"Page 5"</NativeSelectOption>
                        <NativeSelectOption value="6">"Page 6"</NativeSelectOption>
                        <NativeSelectOption value="7">"Page 7"</NativeSelectOption>
                        <NativeSelectOption value="8">"Page 8"</NativeSelectOption>
                        <NativeSelectOption value="9">"Page 9"</NativeSelectOption>
                        <NativeSelectOption value="10">"Page 10"</NativeSelectOption>
                    </NativeSelect>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" size=ButtonSize::Icon attr:aria-label="Go to next page">
                        <Icon icon=lucide::CHEVRON_RIGHT_ICON class="size-4" />
                    </PaginationLink>
                </PaginationItem>
                <PaginationItem>
                    <PaginationLink href="#" size=ButtonSize::Icon attr:aria-label="Go to last page">
                        <Icon icon=lucide::CHEVRON_LAST_ICON class="size-4" />
                    </PaginationLink>
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
