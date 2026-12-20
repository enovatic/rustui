use leptos::prelude::*;
use rustui::*;

#[component]
pub fn CPagination15() -> impl IntoView {
    view! {
        <Pagination>
            <PaginationContent class="w-full justify-between">
                <PaginationItem>
                    <span class="text-muted-foreground text-sm">
                        "Page "
                        <span class="text-foreground font-medium">"1"</span>
                        " of"
                        {" "}
                        <span class="text-foreground font-medium">"10"</span>
                    </span>
                </PaginationItem>
                <PaginationItem class="flex items-center gap-1">
                    <PaginationPrevious href="#" />
                    <PaginationLink href="#" is_active=true>"1"</PaginationLink>
                    <PaginationLink href="#">"2"</PaginationLink>
                    <PaginationLink href="#">"3"</PaginationLink>
                    <PaginationLink href="#">"4"</PaginationLink>
                    <PaginationEllipsis />
                    <PaginationNext href="#" />
                </PaginationItem>
                <PaginationItem>
                    <NativeSelect class="w-28">
                        <NativeSelectOption value="10">"10 / page"</NativeSelectOption>
                        <NativeSelectOption value="20">"20 / page"</NativeSelectOption>
                        <NativeSelectOption value="50">"50 / page"</NativeSelectOption>
                        <NativeSelectOption value="100">"100 / page"</NativeSelectOption>
                    </NativeSelect>
                </PaginationItem>
            </PaginationContent>
        </Pagination>
    }
}
